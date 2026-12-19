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
                    Text(client.expertId.isEmpty ? "Team member" : client.expertId)
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                        .lineLimit(1)
                    Text(client.connectionState.statusLabel)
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
            Image(systemName: "wifi.slash")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(NomiPalette.warn)
            Text("Can't reach local Sora Labs service")
                .font(.system(size: 12.5, weight: .medium))
                .foregroundStyle(NomiPalette.text)
            Spacer(minLength: 8)
            Button("Preview sample data") {
                client.enableOfflinePreview()
            }
            .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))

            Button("Retry") {
                Task { await client.fetchHealth() }
            }
            .buttonStyle(NomiButtonStyle(variant: .primary, size: .compact))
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

    @State private var nameDraft = ""
    @State private var roleDraft = ExpertRoleOption.designLead.rawValue
    @State private var serverURLDraft = ""
    @State private var pinDraft = ""
    @State private var isTesting = false
    @State private var statusMessage: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("Connection & profile")
                        .font(.system(size: 18, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Text("Update your name, role, and local Sora Labs address.")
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

            VStack(spacing: 14) {
                labeledField("Your name") {
                    TextField("Your name", text: $nameDraft)
                        .textFieldStyle(.plain)
                        .font(.system(size: 13))
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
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
                    TextField("http://127.0.0.1:4310", text: $serverURLDraft)
                        .textFieldStyle(.plain)
                        .font(.system(size: 13))
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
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
            .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)

            if let statusMessage {
                Text(statusMessage)
                    .font(.system(size: 12))
                    .foregroundStyle(NomiPalette.warn)
            }

            HStack {
                NomiPill(
                    text: client.connectionState.statusLabel,
                    tone: pillTone
                )
                Spacer()
                Button("Close") {
                    dismiss()
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))

                Button {
                    Task { await saveAndReconnect() }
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
                .disabled(isTesting)
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(24)
        .frame(width: 480)
        .background(NomiPalette.bg)
        .onAppear {
            nameDraft = client.expertId
            roleDraft = client.expertRole
            serverURLDraft = client.serverURL
            pinDraft = client.lanPin
        }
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

    private func saveAndReconnect() async {
        let trimmedName = nameDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        let trimmedURL = serverURLDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedURL.isEmpty else {
            statusMessage = "Enter a valid local address before connecting."
            return
        }

        client.expertId = trimmedName.isEmpty ? client.expertId : trimmedName
        client.expertRole = roleDraft
        client.serverURL = trimmedURL
        client.lanPin = pinDraft.trimmingCharacters(in: .whitespacesAndNewlines)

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
