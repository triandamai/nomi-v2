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
            return "Not Checked"
        case .checking:
            return "Connecting…"
        case .connected(let health):
            if let count = health.referenceCount {
                return "Connected · \(count) refs"
            }
            return "Connected"
        case .offline:
            return "Daemon Offline"
        case .offlinePreview:
            return "Offline Preview"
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
    public var connectionState: LabConnectionState = .idle
    public var lastErrorMessage: String?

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
        let trimmedBase = serverURL.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedBase.isEmpty, var components = URLComponents(string: trimmedBase) else {
            throw LabAPIError.invalidServerURL(serverURL)
        }
        guard let scheme = components.scheme?.lowercased(), scheme == "http" || scheme == "https",
              components.host != nil
        else {
            throw LabAPIError.invalidServerURL(serverURL)
        }

        let normalizedBasePath = components.path.hasSuffix("/")
            ? String(components.path.dropLast())
            : components.path
        let normalizedSuffix = path.hasPrefix("/") ? path : "/\(path)"
        components.path = normalizedBasePath + normalizedSuffix

        let filteredQuery = queryItems.filter { item in
            guard let value = item.value else { return false }
            return !value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        }
        if !filteredQuery.isEmpty {
            components.queryItems = filteredQuery
        }

        guard let finalURL = components.url else {
            throw LabAPIError.invalidServerURL(serverURL)
        }
        return finalURL
    }

    /// Constructs a `URLRequest` with expert identity and optional LAN PIN headers.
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

    @discardableResult
    public func fetchHealth() async -> HealthResponse? {
        connectionState = .checking
        lastErrorMessage = nil
        do {
            let health: HealthResponse = try await perform(method: "GET", path: "/api/health", timeout: 4)
            connectionState = .connected(health)
            return health
        } catch {
            let message = error.localizedDescription
            connectionState = .offline(message)
            lastErrorMessage = message
            return nil
        }
    }

    public func fetchDeck(mode: DeckMode, vertical: String? = nil) async throws -> DeckResponse {
        var query = [URLQueryItem(name: "mode", value: mode.rawValue)]
        if let vertical, !vertical.isEmpty {
            query.append(URLQueryItem(name: "vertical", value: vertical))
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

    private func extractErrorMessage(from data: Data) -> String? {
        if let parsed = try? decoder.decode(ServerErrorEnvelope.self, from: data) {
            return parsed.error ?? parsed.message
        }
        let text = String(data: data, encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines)
        return (text?.isEmpty == false) ? text : nil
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
