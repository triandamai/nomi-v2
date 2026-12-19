import Foundation
import Observation

/// Structured error raised by `LabAPIClient` network and decoding calls.
public enum LabAPIError: LocalizedError, Sendable, Equatable {
    case invalidServerURL(String)
    case invalidInput(String)
    case httpError(statusCode: Int, message: String)
    case invalidResponse
    case decodingFailed(String)

    public var errorDescription: String? {
        switch self {
        case .invalidServerURL(let raw):
            return "Invalid Sora Lab server URL: \(raw)"
        case .invalidInput(let reason):
            return reason
        case .httpError(let statusCode, let message):
            return "Server returned HTTP \(statusCode): \(message)"
        case .invalidResponse:
            return "Server returned an unexpected response."
        case .decodingFailed(let detail):
            return "Could not decode response payload: \(detail)"
        }
    }
}

/// Live connection state displayed in the studio chrome banner.
public enum LabConnectionState: Sendable, Equatable {
    case idle
    case checking
    case connected(HealthResponse)
    case offline(String)
    case offlinePreview

    public var isOffline: Bool {
        if case .offline = self {
            return true
        }
        return false
    }

    public var statusLabel: String {
        switch self {
        case .idle:
            return "Checking…"
        case .checking:
            return "Checking…"
        case .connected(let health):
            if let count = health.referenceCount {
                return "Connected · \(count) sites"
            }
            return "Connected"
        case .offline:
            return "Offline"
        case .offlinePreview:
            return "Sample data"
        }
    }
}

/// Expert role options selectable in the studio header.
public enum ExpertRoleOption: String, CaseIterable, Identifiable, Sendable {
    case designLead = "design_lead"
    case pdReviewer = "pd_reviewer"
    case soraMaintainer = "sora_maintainer"
    case brandDirector = "brand_director"

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .designLead:
            return "Design Lead"
        case .pdReviewer:
            return "PD Reviewer"
        case .soraMaintainer:
            return "Sora Maintainer"
        case .brandDirector:
            return "Brand Director"
        }
    }
}

/// Transport closure type enabling deterministic unit tests without network sockets.
public typealias LabDataLoader = @Sendable (URLRequest) async throws -> (Data, URLResponse)

/// Async HTTP client talking to `eval/sora-lab/server.mjs`.
@MainActor
@Observable
public final class LabAPIClient {
    public var serverURL: String
    public var lanPin: String
    public var expertId: String
    public var expertRole: String
    public var connectionMode: ConnectionMode = .local
    public var portalToken: String = ""
    public var portalEmail: String = ""
    public var portalUserName: String = ""
    public var connectionState: LabConnectionState = .idle
    public var lastErrorMessage: String?

    public var isSignedInToPortal: Bool {
        connectionMode == .portal && !portalToken.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    public var connectionBadgeLabel: String {
        guard connectionMode == .portal else {
            return connectionState.statusLabel
        }
        switch connectionState {
        case .connected(let health):
            if let count = health.referenceCount {
                return "Portal · \(count) sites"
            }
            return "Portal · Connected"
        case .idle, .checking:
            return isSignedInToPortal ? "Portal · Checking…" : "Portal · Sign in"
        case .offline:
            return isSignedInToPortal ? "Portal · Offline" : "Portal · Sign in"
        case .offlinePreview:
            return "Sample data"
        }
    }

    private let loader: LabDataLoader
    private let decoder: JSONDecoder
    private let encoder: JSONEncoder

    public init(
        serverURL: String = "http://127.0.0.1:4310",
        lanPin: String = "",
        expertId: String = NSUserName(),
        expertRole: String = ExpertRoleOption.designLead.rawValue,
        loader: @escaping LabDataLoader = { request in
            try await URLSession.shared.data(for: request)
        }
    ) {
        self.serverURL = serverURL
        self.lanPin = lanPin
        self.expertId = expertId
        self.expertRole = expertRole
        self.loader = loader
        self.decoder = JSONDecoder()
        self.encoder = JSONEncoder()
        self.encoder.outputFormatting = [.sortedKeys]
    }

    /// Builds a validated endpoint URL relative to `serverURL`.
    public func buildURL(path: String, queryItems: [URLQueryItem] = []) throws -> URL {
        try Self.buildEndpointURL(
            base: serverURL,
            path: path,
            queryItems: queryItems,
            rewritePortalPrefix: connectionMode == .portal
        )
    }

    private static func buildEndpointURL(
        base: String,
        path: String,
        queryItems: [URLQueryItem] = [],
        rewritePortalPrefix: Bool
    ) throws -> URL {
        let trimmedBase = base.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedBase.isEmpty, var components = URLComponents(string: trimmedBase) else {
            throw LabAPIError.invalidServerURL(base)
        }
        guard let scheme = components.scheme?.lowercased(), scheme == "http" || scheme == "https",
              components.host != nil
        else {
            throw LabAPIError.invalidServerURL(base)
        }

        let normalizedBasePath = components.path.hasSuffix("/")
            ? String(components.path.dropLast())
            : components.path
        var normalizedSuffix = path.hasPrefix("/") ? path : "/\(path)"
        if rewritePortalPrefix,
           normalizedSuffix.hasPrefix("/api/"),
           !normalizedSuffix.hasPrefix("/api/sora-labs/") {
            normalizedSuffix = "/api/sora-labs/" + normalizedSuffix.dropFirst("/api/".count)
        }
        components.path = normalizedBasePath + normalizedSuffix

        let filteredQuery = queryItems.filter { item in
            guard let value = item.value else { return false }
            return !value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        }
        if !filteredQuery.isEmpty {
            components.queryItems = filteredQuery
        }

        guard let finalURL = components.url else {
            throw LabAPIError.invalidServerURL(base)
        }
        return finalURL
    }

    /// Constructs a `URLRequest` with expert identity, optional LAN PIN, and Portal bearer headers.
    public func makeRequest(
        method: String,
        path: String,
        queryItems: [URLQueryItem] = [],
        bodyData: Data? = nil,
        timeout: TimeInterval = 20
    ) throws -> URLRequest {
        let url = try buildURL(path: path, queryItems: queryItems)
        var request = URLRequest(url: url, timeoutInterval: timeout)
        request.httpMethod = method
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if !expertId.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            request.setValue(expertId, forHTTPHeaderField: "X-Expert-Id")
        }
        if !expertRole.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            request.setValue(expertRole, forHTTPHeaderField: "X-Expert-Role")
        }
        let token = portalToken.trimmingCharacters(in: .whitespacesAndNewlines)
        if connectionMode == .portal, !token.isEmpty {
            request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        }
        let pin = lanPin.trimmingCharacters(in: .whitespacesAndNewlines)
        if !pin.isEmpty {
            request.setValue(pin, forHTTPHeaderField: "X-Sora-Pin")
        }
        if let bodyData {
            request.httpBody = bodyData
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }
        return request
    }

    public func resolveMediaURL(_ rawPath: String?) -> URL? {
        guard let trimmed = rawPath?.trimmingCharacters(in: .whitespacesAndNewlines), !trimmed.isEmpty else {
            return nil
        }
        if let absolute = URL(string: trimmed),
           let scheme = absolute.scheme?.lowercased(),
           scheme == "http" || scheme == "https" {
            return absolute
        }
        let pathPart: String
        var queryItems: [URLQueryItem] = []
        if let components = URLComponents(string: trimmed) {
            pathPart = components.path
            queryItems = components.queryItems ?? []
        } else {
            pathPart = trimmed
        }
        return try? buildURL(path: pathPart, queryItems: queryItems)
    }

    public func fetchImageData(for rawPath: String) async throws -> Data {
        guard let targetURL = resolveMediaURL(rawPath) else {
            throw LabAPIError.invalidInput("Invalid media path.")
        }
        let request: URLRequest
        if let scheme = targetURL.scheme?.lowercased(),
           (scheme == "http" || scheme == "https"),
           rawPath.trimmingCharacters(in: .whitespacesAndNewlines).hasPrefix("http") {
            var direct = URLRequest(url: targetURL, timeoutInterval: 20)
            direct.httpMethod = "GET"
            direct.setValue("image/*", forHTTPHeaderField: "Accept")
            if isSameOriginAsServer(targetURL) {
                let token = portalToken.trimmingCharacters(in: .whitespacesAndNewlines)
                if connectionMode == .portal, !token.isEmpty {
                    direct.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
                }
                let pin = lanPin.trimmingCharacters(in: .whitespacesAndNewlines)
                if !pin.isEmpty {
                    direct.setValue(pin, forHTTPHeaderField: "X-Sora-Pin")
                }
            }
            request = direct
        } else {
            let comps = URLComponents(string: rawPath.trimmingCharacters(in: .whitespacesAndNewlines))
            var built = try makeRequest(
                method: "GET",
                path: comps?.path ?? rawPath,
                queryItems: comps?.queryItems ?? [],
                timeout: 20
            )
            built.setValue("image/*", forHTTPHeaderField: "Accept")
            request = built
        }

        let (data, rawResponse) = try await loader(request)
        guard let http = rawResponse as? HTTPURLResponse else {
            throw LabAPIError.invalidResponse
        }
        guard (200...299).contains(http.statusCode) else {
            throw LabAPIError.httpError(statusCode: http.statusCode, message: "Image unavailable")
        }
        return data
    }

    public func friendlyErrorMessage(for error: Error) -> String {
        if let apiError = error as? LabAPIError {
            switch apiError {
            case .invalidServerURL:
                return connectionMode == .portal
                    ? "Enter a valid Nomi Portal address to connect."
                    : "Enter a valid local server address to connect."
            case .invalidInput(let reason):
                return reason
            case .httpError(let statusCode, _):
                switch statusCode {
                case 401, 403:
                    return connectionMode == .portal
                        ? "Sign in with your Nomi Portal email and password to continue."
                        : "Check your LAN PIN and try again."
                case 404:
                    return "We couldn't find that item on the server."
                case 408, 504:
                    return "The request took too long. Please try again."
                default:
                    return "Something went wrong on the server. Please try again."
                }
            case .invalidResponse, .decodingFailed:
                return "We received unexpected data from the server. Please refresh and try again."
            }
        }
        if let urlError = error as? URLError {
            switch urlError.code {
            case .cannotConnectToHost, .cannotFindHost, .networkConnectionLost, .notConnectedToInternet:
                return connectionMode == .portal
                    ? "Can't reach Nomi Portal right now."
                    : "Can't reach the local lab server right now."
            case .timedOut:
                return "The connection timed out. Please try again."
            default:
                return connectionMode == .portal
                    ? "Connection failed. Check your internet connection and Portal address."
                    : "Connection failed. Check that the local server is running."
            }
        }
        return "Something went wrong. Please try again."
    }

    /// Signs in against Nomi Portal and persists only the revocable bearer token and metadata.
    public func loginToPortal(
        portalURL: String,
        email: String,
        password: String,
        deviceName: String = "Sora Labs Mac",
        sessionURL: URL? = defaultSessionFileURL()
    ) async throws -> PortalUser {
        let trimmedURL = portalURL.trimmingCharacters(in: .whitespacesAndNewlines)
        let trimmedEmail = email.trimmingCharacters(in: .whitespacesAndNewlines)
        let trimmedDevice = deviceName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedURL.isEmpty else {
            throw LabAPIError.invalidServerURL(portalURL)
        }
        guard !trimmedEmail.isEmpty else {
            throw LabAPIError.invalidInput("Enter your Nomi Portal email address.")
        }
        guard !password.isEmpty else {
            throw LabAPIError.invalidInput("Enter your Nomi Portal password.")
        }

        let loginURL = try Self.buildEndpointURL(
            base: trimmedURL,
            path: "/api/sora-labs/auth/login",
            rewritePortalPrefix: false
        )
        let payload = PortalLoginRequest(
            email: trimmedEmail,
            password: password,
            deviceName: trimmedDevice.isEmpty ? "Sora Labs Mac" : trimmedDevice
        )
        var request = URLRequest(url: loginURL, timeoutInterval: 20)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try encoder.encode(payload)

        let (data, rawResponse) = try await loader(request)
        guard let http = rawResponse as? HTTPURLResponse else {
            throw LabAPIError.invalidResponse
        }
        guard (200...299).contains(http.statusCode) else {
            let serverMsg = extractErrorMessage(from: data)
            let fallback = (http.statusCode == 401 || http.statusCode == 403)
                ? "Sign in with your Nomi Portal email and password to continue."
                : HTTPURLResponse.localizedString(forStatusCode: http.statusCode)
            throw LabAPIError.httpError(statusCode: http.statusCode, message: serverMsg ?? fallback)
        }

        let auth: PortalAuthResponse
        do {
            auth = try decoder.decode(PortalAuthResponse.self, from: data)
        } catch {
            throw LabAPIError.decodingFailed(error.localizedDescription)
        }
        guard auth.ok, !auth.token.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw LabAPIError.invalidResponse
        }

        connectionMode = .portal
        serverURL = trimmedURL
        portalToken = auth.token
        portalEmail = auth.user.email
        portalUserName = auth.user.name
        expertId = auth.user.name
        lastErrorMessage = nil

        if let sessionURL {
            try saveSession(to: sessionURL)
        }
        await fetchHealth()
        return auth.user
    }

    /// Best-effort server logout followed by clearing local Portal token and saved session file.
    public func logoutFromPortal(sessionURL: URL? = defaultSessionFileURL()) async {
        if isSignedInToPortal,
           let request = try? makeRequest(method: "POST", path: "/api/sora-labs/auth/logout", timeout: 5) {
            _ = try? await loader(request)
        }

        portalToken = ""
        portalEmail = ""
        portalUserName = ""
        connectionState = .idle
        lastErrorMessage = nil

        if let sessionURL {
            try? FileManager.default.removeItem(at: sessionURL)
        }
    }

    /// Default path under Application Support for storing non-password session state.
    public static func defaultSessionFileURL() -> URL {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support", isDirectory: true)
        return base
            .appendingPathComponent("SoraLabs", isDirectory: true)
            .appendingPathComponent("session.json")
    }

    /// Persists connection mode and revocable Portal token with POSIX `0o600` permissions.
    public func saveSession(to url: URL = defaultSessionFileURL()) throws {
        let dir = url.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)

        let session = SavedLabSession(
            connectionMode: connectionMode,
            serverURL: serverURL,
            portalToken: portalToken,
            portalEmail: portalEmail,
            portalUserName: portalUserName,
            expertRole: expertRole
        )
        let sessionEncoder = JSONEncoder()
        sessionEncoder.outputFormatting = [.sortedKeys, .prettyPrinted]
        let data = try sessionEncoder.encode(session)
        try data.write(to: url, options: [.atomic])
        try FileManager.default.setAttributes(
            [.posixPermissions: NSNumber(value: Int16(0o600))],
            ofItemAtPath: url.path
        )
    }

    /// Restores a previously saved session without throwing when missing or unreadable.
    @discardableResult
    public func loadSession(from url: URL = defaultSessionFileURL()) -> Bool {
        guard let data = try? Data(contentsOf: url),
              let saved = try? decoder.decode(SavedLabSession.self, from: data)
        else {
            return false
        }
        connectionMode = saved.connectionMode
        serverURL = saved.serverURL
        portalToken = saved.portalToken
        portalEmail = saved.portalEmail
        portalUserName = saved.portalUserName
        expertRole = saved.expertRole
        if saved.connectionMode == .portal,
           !saved.portalUserName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            expertId = saved.portalUserName
        }
        return true
    }

    /// Restores session state from the default Application Support location.
    public func loadDefaultSession() {
        _ = loadSession(from: Self.defaultSessionFileURL())
    }

    @discardableResult
    public func fetchHealth() async -> HealthResponse? {
        connectionState = .checking
        lastErrorMessage = nil
        do {
            let health: HealthResponse = try await perform(method: "GET", path: "/api/health", timeout: 4)
            connectionState = .connected(health)
            return health
        } catch {
            let message = friendlyErrorMessage(for: error)
            connectionState = .offline(message)
            lastErrorMessage = message
            return nil
        }
    }

    public func fetchDeck(
        mode: DeckMode,
        subject: String? = nil,
        vertical: String? = nil
    ) async throws -> DeckResponse {
        var query = [URLQueryItem(name: "mode", value: mode.rawValue)]
        if mode != .golden10 {
            if let subject, !subject.isEmpty, subject != "all" {
                query.append(URLQueryItem(name: "subject", value: subject))
            }
            if let vertical, !vertical.isEmpty {
                query.append(URLQueryItem(name: "vertical", value: vertical))
            }
        }
        return try await perform(method: "GET", path: "/api/deck", queryItems: query)
    }

    public func submitVote(_ payload: VotePayload) async throws -> VoteResponse {
        let body = try encoder.encode(payload)
        return try await perform(method: "POST", path: "/api/vote", bodyData: body)
    }

    public func fetchLeaderboard() async throws -> LeaderboardResponse {
        try await perform(method: "GET", path: "/api/leaderboard")
    }

    public func fetchReferences(
        query: String? = nil,
        vertical: String? = nil,
        tier: String? = nil
    ) async throws -> ReferencesResponse {
        var items: [URLQueryItem] = []
        if let query, !query.isEmpty {
            items.append(URLQueryItem(name: "q", value: query))
        }
        if let vertical, !vertical.isEmpty, vertical != "all" {
            items.append(URLQueryItem(name: "vertical", value: vertical))
        }
        if let tier, !tier.isEmpty, tier != "all" {
            items.append(URLQueryItem(name: "tier", value: tier))
        }
        return try await perform(method: "GET", path: "/api/references", queryItems: items)
    }

    public func fetchReferenceDetail(slug: String) async throws -> BrandSystemResponse {
        let cleanSlug = slug.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !cleanSlug.isEmpty else {
            throw LabAPIError.invalidInput("Reference slug cannot be empty.")
        }
        let encodedSlug = cleanSlug.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? cleanSlug
        return try await perform(method: "GET", path: "/api/references/\(encodedSlug)")
    }

    public func runExtract(url: String) async throws -> BrandSystemResponse {
        let trimmed = url.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let parsed = URL(string: trimmed),
              let scheme = parsed.scheme?.lowercased(),
              scheme == "http" || scheme == "https",
              parsed.host != nil
        else {
            throw LabAPIError.invalidInput("Enter a valid http(s) URL to extract.")
        }
        let payload = ExtractRequest(url: trimmed)
        let body = try encoder.encode(payload)
        return try await perform(method: "POST", path: "/api/extract", bodyData: body, timeout: 60)
    }

    public func runVerify(
        referenceSlug: String,
        referenceURL: String? = nil,
        candidatePath: String,
        mode: VerificationMode
    ) async throws -> VerificationReport {
        let cleanCandidate = candidatePath.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !cleanCandidate.isEmpty else {
            throw LabAPIError.invalidInput("Provide a built page URL or Sora .pen path to verify.")
        }
        let payload = VerifyRequest(
            referenceSlug: referenceSlug,
            referenceURL: referenceURL,
            candidatePath: cleanCandidate,
            mode: mode
        )
        let body = try encoder.encode(payload)
        return try await perform(method: "POST", path: "/api/verify", bodyData: body, timeout: 60)
    }

    public func fetchVerifications() async throws -> VerificationsListResponse {
        try await perform(method: "GET", path: "/api/verifications")
    }

    public func fetchGenerations() async throws -> GenerationsResponse {
        try await perform(method: "GET", path: "/api/generations")
    }

    public func enableOfflinePreview() {
        connectionState = .offlinePreview
        lastErrorMessage = nil
    }

    private func perform<Response: Decodable & Sendable>(
        method: String,
        path: String,
        queryItems: [URLQueryItem] = [],
        bodyData: Data? = nil,
        timeout: TimeInterval = 20
    ) async throws -> Response {
        let request = try makeRequest(
            method: method,
            path: path,
            queryItems: queryItems,
            bodyData: bodyData,
            timeout: timeout
        )
        let (data, rawResponse) = try await loader(request)
        guard let http = rawResponse as? HTTPURLResponse else {
            throw LabAPIError.invalidResponse
        }
        guard (200...299).contains(http.statusCode) else {
            let serverMsg = extractErrorMessage(from: data) ?? HTTPURLResponse.localizedString(forStatusCode: http.statusCode)
            throw LabAPIError.httpError(statusCode: http.statusCode, message: serverMsg)
        }
        do {
            return try decoder.decode(Response.self, from: data)
        } catch {
            throw LabAPIError.decodingFailed(error.localizedDescription)
        }
    }

    private func isSameOriginAsServer(_ url: URL) -> Bool {
        guard let server = URL(string: serverURL.trimmingCharacters(in: .whitespacesAndNewlines)),
              let serverScheme = server.scheme?.lowercased(),
              let targetScheme = url.scheme?.lowercased(),
              serverScheme == targetScheme,
              let serverHost = server.host?.lowercased(),
              let targetHost = url.host?.lowercased(),
              serverHost == targetHost
        else {
            return false
        }
        let serverPort = server.port ?? (serverScheme == "https" ? 443 : 80)
        let targetPort = url.port ?? (targetScheme == "https" ? 443 : 80)
        return serverPort == targetPort
    }

    private func extractErrorMessage(from data: Data) -> String? {
        if let parsed = try? decoder.decode(ServerErrorEnvelope.self, from: data) {
            return parsed.error ?? parsed.message
        }
        let text = String(data: data, encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines)
        return (text?.isEmpty == false) ? text : nil
    }
}

private struct PortalLoginRequest: Codable, Sendable {
    let email: String
    let password: String
    let deviceName: String

    enum CodingKeys: String, CodingKey {
        case email
        case password
        case deviceName = "device_name"
    }
}

private struct ExtractRequest: Codable, Sendable {
    let url: String
}

private struct VerifyRequest: Codable, Sendable {
    let referenceSlug: String
    let referenceURL: String?
    let candidatePath: String
    let mode: VerificationMode

    enum CodingKeys: String, CodingKey {
        case referenceSlug = "reference_slug"
        case referenceURL = "reference_url"
        case candidatePath = "candidate_path"
        case mode
    }
}

private struct ServerErrorEnvelope: Codable, Sendable {
    let error: String?
    let message: String?
}
