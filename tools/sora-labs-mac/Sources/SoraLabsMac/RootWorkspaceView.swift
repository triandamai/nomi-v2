import SoraLabsCore
import SwiftUI

enum StudioWorkspace: Int, CaseIterable, Identifiable {
    case vote = 1
    case rankings = 2
    case library = 3
    case checkBuild = 4

    var id: Int { rawValue }

    var title: String {
        switch self {
        case .vote: return "Vote"
        case .rankings: return "Rankings"
        case .library: return "Library"
        case .checkBuild: return "Check Build"
        }
    }

    var subtitle: String {
        switch self {
        case .vote: return "Pick the better design"
        case .rankings: return "Team scores & top picks"
        case .library: return "Sites & extractor"
        case .checkBuild: return "Verify pages & progress"
        }
    }

    var symbol: String {
        switch self {
        case .vote: return "hand.thumbsup"
        case .rankings: return "chart.bar"
        case .library: return "square.grid.2x2"
        case .checkBuild: return "checkmark.shield"
        }
    }

    var shortcutDigit: KeyEquivalent {
        switch self {
        case .vote: return "1"
        case .rankings: return "2"
        case .library: return "3"
        case .checkBuild: return "4"
        }
    }
}

struct RootWorkspaceView: View {
    @Bindable var client: LabAPIClient
    @Binding var selectedWorkspace: StudioWorkspace
    @Binding var appearanceRaw: String

    @State private var showSettingsSheet = false

    private var appearance: NomiAppearance {
        NomiAppearance(rawValue: appearanceRaw) ?? .system
    }

    var body: some View {
        HStack(spacing: 0) {
            sidebar
                .frame(width: 248)
                .frame(maxHeight: .infinity)
                .background(NomiPalette.rail)

            Rectangle()
                .fill(NomiPalette.border)
                .frame(width: 1)
                .ignoresSafeArea()

            VStack(spacing: 0) {
                if client.connectionState.isOffline {
                    offlineBanner
                } else if client.connectionState == .offlinePreview {
                    previewBanner
                }

                workspaceContent
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .background(NomiPalette.bg)
        }
        .background(NomiPalette.bg)
        .sheet(isPresented: $showSettingsSheet) {
            ServerSettingsSheet(client: client)
        }
        .task {
            await client.fetchHealth()
        }
    }

    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: 4) {
                NomiWordmarkView(height: 18)
                Text("Sora Labs")
                    .font(.system(size: 12, weight: .medium))
                    .foregroundStyle(NomiPalette.text2)
            }
            .padding(.horizontal, 16)
            .padding(.top, 22)
            .padding(.bottom, 22)

            VStack(spacing: 4) {
                ForEach(StudioWorkspace.allCases) { workspace in
                    SidebarNavRow(
                        workspace: workspace,
                        subtitleOverride: workspace == .library ? librarySubtitle : nil,
                        isSelected: selectedWorkspace == workspace
                    ) {
                        selectedWorkspace = workspace
                    }
                }
            }
            .padding(.horizontal, 10)

            Spacer(minLength: 24)

            VStack(alignment: .leading, spacing: 14) {
                appearanceSwitcher
                profileConnectionRow
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 16)
        }
    }

    private var librarySubtitle: String {
        if case let .connected(health) = client.connectionState,
           let count = health.referenceCount,
           count > 0 {
            return "\(count) sites & extractor"
        }
        return StudioWorkspace.library.subtitle
    }

    private var appearanceSwitcher: some View {
        HStack(spacing: 3) {
            ForEach(NomiAppearance.allCases) { option in
                let isActive = appearance == option
                Button {
                    appearanceRaw = option.rawValue
                } label: {
                    HStack(spacing: 3) {
                        Image(systemName: option.symbol)
                            .font(.system(size: 9.5, weight: .semibold))
                        Text(option == .system ? "Auto" : option.label)
                            .font(.system(size: 11, weight: isActive ? .semibold : .medium))
                            .lineLimit(1)
                            .minimumScaleFactor(0.85)
                    }
                    .padding(.horizontal, 4)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 6)
                    .foregroundStyle(isActive ? NomiPalette.text : NomiPalette.text2)
                    .background(
                        isActive ? NomiPalette.surface : Color.clear,
                        in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                            .strokeBorder(isActive ? NomiPalette.border : Color.clear, lineWidth: 1)
                    )
                }
                .buttonStyle(.plain)
            }
        }
        .padding(3)
        .background(
            NomiPalette.surface2,
            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                .strokeBorder(NomiPalette.border, lineWidth: 1)
        )
    }

    private var profileConnectionRow: some View {
        Button {
            showSettingsSheet = true
        } label: {
            HStack(spacing: 10) {
                Circle()
                    .fill(statusDotColor)
                    .frame(width: 8, height: 8)
                VStack(alignment: .leading, spacing: 2) {
                    Text(displayUserName)
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                        .lineLimit(1)
                    Text(client.connectionBadgeLabel)
                        .font(.system(size: 11))
                        .foregroundStyle(NomiPalette.text2)
                        .lineLimit(1)
                }
                Spacer(minLength: 4)
                Image(systemName: "slider.horizontal.3")
                    .font(.system(size: 11, weight: .medium))
                    .foregroundStyle(NomiPalette.text3)
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 9)
            .background(
                NomiPalette.surface.opacity(0.75),
                in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    .strokeBorder(NomiPalette.border, lineWidth: 1)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help("Open connection and profile settings")
    }

    private var displayUserName: String {
        if client.isSignedInToPortal, !client.portalUserName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            return client.portalUserName
        }
        return client.expertId.isEmpty ? "Team member" : client.expertId
    }

    private var statusDotColor: Color {
        switch client.connectionState {
        case .connected:
            return NomiPalette.accent
        case .checking, .offlinePreview:
            return NomiPalette.warn
        case .offline:
            return NomiPalette.danger
        case .idle:
            return NomiPalette.text3
        }
    }

    @ViewBuilder
    private var workspaceContent: some View {
        switch selectedWorkspace {
        case .vote:
            SwipeArenaView(client: client, onOpenRankings: { selectedWorkspace = .rankings })
        case .rankings:
            LeaderboardView(client: client, onStartVoting: { selectedWorkspace = .vote })
        case .library:
            MoodboardView(client: client)
        case .checkBuild:
            VerifierView(client: client)
        }
    }

    private var offlineBanner: some View {
        HStack(spacing: 12) {
            Image(systemName: client.connectionMode == .portal && !client.isSignedInToPortal ? "person.crop.circle.badge.exclamationmark" : "wifi.slash")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(NomiPalette.warn)
            Text(offlineBannerMessage)
                .font(.system(size: 12.5, weight: .medium))
                .foregroundStyle(NomiPalette.text)
            Spacer(minLength: 8)
            Button("Preview sample data") {
                client.enableOfflinePreview()
            }
            .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))

            if client.connectionMode == .portal && !client.isSignedInToPortal {
                Button("Sign in") {
                    showSettingsSheet = true
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .compact))
            } else {
                Button("Retry") {
                    Task { await client.fetchHealth() }
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .compact))
            }
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 10)
        .background(NomiPalette.warnSoft)
        .overlay(alignment: .bottom) {
            Rectangle()
                .fill(NomiPalette.warn.opacity(0.22))
                .frame(height: 1)
        }
    }

    private var offlineBannerMessage: String {
        if client.connectionMode == .portal {
            if !client.isSignedInToPortal {
                return "Sign in to Nomi Portal to load team designs"
            }
            return client.lastErrorMessage ?? "Can't reach Nomi Portal right now."
        }
        return "Can't reach local Sora Labs service"
    }

    private var previewBanner: some View {
        HStack(spacing: 10) {
            Image(systemName: "eye")
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(NomiPalette.warn)
            Text("Sample data")
                .font(.system(size: 12.5, weight: .semibold))
                .foregroundStyle(NomiPalette.text)
            Text("Showing built-in examples while disconnected.")
                .font(.system(size: 12))
                .foregroundStyle(NomiPalette.text2)
            Spacer(minLength: 8)
            Button("Reconnect") {
                Task { await client.fetchHealth() }
            }
            .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 9)
        .background(NomiPalette.warnSoft.opacity(0.75))
        .overlay(alignment: .bottom) {
            Rectangle()
                .fill(NomiPalette.warn.opacity(0.20))
                .frame(height: 1)
        }
    }
}

private struct SidebarNavRow: View {
    let workspace: StudioWorkspace
    var subtitleOverride: String? = nil
    let isSelected: Bool
    let action: () -> Void

    @State private var isHovering = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 10) {
                Image(systemName: workspace.symbol)
                    .font(.system(size: 14, weight: .semibold))
                    .foregroundStyle(isSelected ? NomiPalette.accentText : NomiPalette.text2)
                    .frame(width: 20)

                VStack(alignment: .leading, spacing: 1.5) {
                    Text(workspace.title)
                        .font(.system(size: 13.5, weight: .semibold))
                        .foregroundStyle(isSelected ? NomiPalette.accentText : NomiPalette.text)
                    Text(subtitleOverride ?? workspace.subtitle)
                        .font(.system(size: 11))
                        .foregroundStyle(isSelected ? NomiPalette.accentText.opacity(0.8) : NomiPalette.text3)
                        .lineLimit(1)
                }

                Spacer(minLength: 4)

                Text("⌘\(workspace.rawValue)")
                    .font(.system(size: 10.5, weight: .medium))
                    .monospacedDigit()
                    .foregroundStyle(isSelected ? NomiPalette.accentText.opacity(0.75) : NomiPalette.text3)
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 9)
            .background(rowBackground, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    .strokeBorder(isSelected ? NomiPalette.accent.opacity(0.18) : Color.clear, lineWidth: 1)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { isHovering = $0 }
        .animation(.easeOut(duration: 0.12), value: isHovering)
        .animation(.easeOut(duration: 0.12), value: isSelected)
    }

    private var rowBackground: Color {
        if isSelected {
            return NomiPalette.accentSoft
        }
        return isHovering ? NomiPalette.surface2.opacity(0.85) : Color.clear
    }
}

struct ServerSettingsSheet: View {
    @Bindable var client: LabAPIClient
    @Environment(\.dismiss) private var dismiss

    @State private var modeDraft: ConnectionMode = .local
    @State private var portalURLDraft = "https://portal.nomi.build"
    @State private var emailDraft = ""
    @State private var passwordDraft = ""
    @State private var nameDraft = ""
    @State private var roleDraft = ExpertRoleOption.designLead.rawValue
    @State private var serverURLDraft = "http://127.0.0.1:4310"
    @State private var pinDraft = ""
    @State private var isTesting = false
    @State private var isSigningOut = false
    @State private var statusMessage: String?

    private var isBusy: Bool {
        isTesting || isSigningOut
    }

    private var selectedRoleName: String {
        ExpertRoleOption(rawValue: client.expertRole)?.displayName ?? "Member"
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("Connection & profile")
                        .font(.system(size: 18, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Text(modeDraft == .portal
                        ? "Sign in with your Nomi Portal account to work online."
                        : "Update your name, role, and local Sora Labs address.")
                        .font(.system(size: 12.5))
                        .foregroundStyle(NomiPalette.text2)
                }
                Spacer()
                Button {
                    dismiss()
                } label: {
                    Image(systemName: "xmark")
                        .font(.system(size: 12, weight: .semibold))
                }
                .buttonStyle(NomiButtonStyle(variant: .ghost, size: .compact))
                .keyboardShortcut(.cancelAction)
            }

            Picker("Connection mode", selection: $modeDraft) {
                Text("Online (Nomi Portal)").tag(ConnectionMode.portal)
                Text("Local").tag(ConnectionMode.local)
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .onChange(of: modeDraft) { _, _ in
                statusMessage = nil
            }

            Group {
                if modeDraft == .portal {
                    portalFields
                } else {
                    localFields
                }
            }
            .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)

            if let statusMessage {
                HStack(spacing: 8) {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .font(.system(size: 11.5, weight: .semibold))
                        .foregroundStyle(NomiPalette.warn)
                    Text(statusMessage)
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 12)
                .padding(.vertical, 9)
                .background(NomiPalette.warnSoft, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                .overlay(
                    RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        .strokeBorder(NomiPalette.warn.opacity(0.28), lineWidth: 1)
                )
            }

            HStack(spacing: 10) {
                NomiPill(
                    text: client.connectionBadgeLabel,
                    tone: pillTone
                )
                Spacer()
                Button("Close") {
                    dismiss()
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))

                primaryActionButton
            }
        }
        .padding(24)
        .frame(width: 480)
        .background(NomiPalette.bg)
        .onAppear {
            modeDraft = client.connectionMode
            portalURLDraft = client.connectionMode == .portal ? client.serverURL : "https://portal.nomi.build"
            emailDraft = client.portalEmail
            passwordDraft = ""
            nameDraft = client.expertId
            roleDraft = client.expertRole
            serverURLDraft = client.connectionMode == .local ? client.serverURL : "http://127.0.0.1:4310"
            pinDraft = client.lanPin
        }
    }

    private var portalFields: some View {
        VStack(spacing: 14) {
            labeledField("Portal address") {
                styledTextField("https://portal.nomi.build", text: $portalURLDraft)
            }

            if client.isSignedInToPortal {
                HStack(spacing: 12) {
                    VStack(alignment: .leading, spacing: 3) {
                        Text(client.portalUserName.isEmpty ? client.portalEmail : client.portalUserName)
                            .font(.system(size: 13.5, weight: .semibold))
                            .foregroundStyle(NomiPalette.text)
                            .lineLimit(1)
                        Text(client.portalEmail)
                            .font(.system(size: 12))
                            .foregroundStyle(NomiPalette.text2)
                            .lineLimit(1)
                    }
                    Spacer(minLength: 8)
                    NomiPill(text: selectedRoleName, tone: .accent)
                }
                .padding(12)
                .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                .overlay(
                    RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        .strokeBorder(NomiPalette.border, lineWidth: 1)
                )

                HStack {
                    Spacer()
                    Button {
                        Task { await signOutPortal() }
                    } label: {
                        if isSigningOut {
                            HStack(spacing: 6) {
                                ProgressView()
                                    .controlSize(.small)
                                Text("Signing out…")
                            }
                        } else {
                            Text("Sign out")
                        }
                    }
                    .buttonStyle(NomiButtonStyle(variant: .danger, size: .compact))
                    .disabled(isBusy)
                }
            } else {
                labeledField("Work email") {
                    styledTextField("name@nomi.build", text: $emailDraft)
                }

                labeledField("Portal password") {
                    SecureField("Enter your password", text: $passwordDraft)
                        .textFieldStyle(.plain)
                        .font(.system(size: 13))
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
                }
            }
        }
    }

    private var localFields: some View {
        VStack(spacing: 14) {
            labeledField("Your name") {
                styledTextField("Your name", text: $nameDraft)
            }

            labeledField("Role") {
                Picker("Role", selection: $roleDraft) {
                    ForEach(ExpertRoleOption.allCases) { option in
                        Text(option.displayName).tag(option.rawValue)
                    }
                }
                .labelsHidden()
                .frame(maxWidth: .infinity, alignment: .leading)
            }

            labeledField("Local address") {
                styledTextField("http://127.0.0.1:4310", text: $serverURLDraft)
            }

            labeledField("Optional team PIN") {
                SecureField("Leave blank if not needed", text: $pinDraft)
                    .textFieldStyle(.plain)
                    .font(.system(size: 13))
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                    .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
            }
        }
    }

    @ViewBuilder
    private var primaryActionButton: some View {
        if modeDraft == .portal && !client.isSignedInToPortal {
            Button {
                Task { await signInToPortal() }
            } label: {
                if isTesting {
                    HStack(spacing: 6) {
                        ProgressView()
                            .controlSize(.small)
                        Text("Signing in…")
                    }
                } else {
                    Text("Sign in")
                }
            }
            .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
            .disabled(isBusy)
            .keyboardShortcut(.defaultAction)
        } else if modeDraft == .portal {
            Button {
                Task { await reconnectPortal() }
            } label: {
                if isTesting {
                    HStack(spacing: 6) {
                        ProgressView()
                            .controlSize(.small)
                        Text("Connecting…")
                    }
                } else {
                    Text("Reconnect")
                }
            }
            .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
            .disabled(isBusy)
            .keyboardShortcut(.defaultAction)
        } else {
            Button {
                Task { await saveAndReconnectLocal() }
            } label: {
                if isTesting {
                    HStack(spacing: 6) {
                        ProgressView()
                            .controlSize(.small)
                        Text("Connecting…")
                    }
                } else {
                    Text("Save & reconnect")
                }
            }
            .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
            .disabled(isBusy)
            .keyboardShortcut(.defaultAction)
        }
    }

    private func styledTextField(_ placeholder: String, text: Binding<String>) -> some View {
        TextField(placeholder, text: text)
            .textFieldStyle(.plain)
            .font(.system(size: 13))
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
    }

    private var pillTone: NomiPillTone {
        switch client.connectionState {
        case .connected:
            return .accent
        case .checking, .offlinePreview:
            return .warn
        case .offline:
            return .danger
        case .idle:
            return .neutral
        }
    }

    private func labeledField<Content: View>(_ label: String, @ViewBuilder content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 5) {
            Text(label)
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(NomiPalette.text2)
            content()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func signInToPortal() async {
        let trimmedURL = portalURLDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        let trimmedEmail = emailDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedURL.isEmpty else {
            statusMessage = "Enter a valid Nomi Portal address to connect."
            return
        }
        guard !trimmedEmail.isEmpty else {
            statusMessage = "Enter your Nomi Portal email address."
            return
        }
        guard !passwordDraft.isEmpty else {
            statusMessage = "Enter your Nomi Portal password."
            return
        }

        isTesting = true
        statusMessage = nil
        defer { isTesting = false }

        do {
            _ = try await client.loginToPortal(
                portalURL: trimmedURL,
                email: trimmedEmail,
                password: passwordDraft
            )
            passwordDraft = ""
            if case .connected = client.connectionState {
                dismiss()
            } else {
                statusMessage = client.lastErrorMessage ?? "Signed in, but couldn't verify Portal health."
            }
        } catch {
            statusMessage = plainPortalSignInError(for: error)
        }
    }

    private func plainPortalSignInError(for error: Error) -> String {
        if case let LabAPIError.httpError(statusCode, _) = error,
           statusCode == 401 || statusCode == 403 {
            return "Sign in with your Nomi Portal email and password to continue."
        }
        return client.friendlyErrorMessage(for: error)
    }

    private func reconnectPortal() async {
        let trimmedURL = portalURLDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedURL.isEmpty else {
            statusMessage = "Enter a valid Nomi Portal address to connect."
            return
        }

        client.connectionMode = .portal
        client.serverURL = trimmedURL
        try? client.saveSession()

        isTesting = true
        statusMessage = nil
        defer { isTesting = false }

        if let _ = await client.fetchHealth() {
            dismiss()
        } else {
            statusMessage = client.lastErrorMessage ?? "Can't reach Nomi Portal right now."
        }
    }

    private func signOutPortal() async {
        isSigningOut = true
        statusMessage = nil
        defer { isSigningOut = false }

        await client.logoutFromPortal()
        passwordDraft = ""
    }

    private func saveAndReconnectLocal() async {
        let trimmedName = nameDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        let trimmedURL = serverURLDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedURL.isEmpty else {
            statusMessage = "Enter a valid local address before connecting."
            return
        }

        client.connectionMode = .local
        client.expertId = trimmedName.isEmpty ? client.expertId : trimmedName
        client.expertRole = roleDraft
        client.serverURL = trimmedURL
        client.lanPin = pinDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        try? client.saveSession()

        isTesting = true
        statusMessage = nil
        defer { isTesting = false }

        if let _ = await client.fetchHealth() {
            dismiss()
        } else {
            statusMessage = client.lastErrorMessage ?? "Can't reach local Sora Labs service."
        }
    }
}
