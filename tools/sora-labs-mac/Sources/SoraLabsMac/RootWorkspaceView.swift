import SoraLabsCore
import SwiftUI

enum StudioWorkspace: Int, CaseIterable, Identifiable {
    case swipeArena = 1
    case leaderboard = 2
    case moodboard = 3
    case extractor = 4
    case verifier = 5
    case evolution = 6

    var id: Int { rawValue }

    var title: String {
        switch self {
        case .swipeArena: return "Swipe Arena"
        case .leaderboard: return "Leaderboard"
        case .moodboard: return "Moodboard"
        case .extractor: return "Extractor"
        case .verifier: return "Verifier"
        case .evolution: return "Evolution"
        }
    }

    var symbol: String {
        switch self {
        case .swipeArena: return "rectangle.stack.badge.play"
        case .leaderboard: return "chart.bar.xaxis"
        case .moodboard: return "square.grid.3x3"
        case .extractor: return "wand.and.stars"
        case .verifier: return "checkmark.seal"
        case .evolution: return "arrow.triangle.branch"
        }
    }

    var shortcutDigit: KeyEquivalent {
        switch self {
        case .swipeArena: return "1"
        case .leaderboard: return "2"
        case .moodboard: return "3"
        case .extractor: return "4"
        case .verifier: return "5"
        case .evolution: return "6"
        }
    }
}

struct RootWorkspaceView: View {
    @Bindable var client: LabAPIClient
    @Binding var selectedWorkspace: StudioWorkspace

    @State private var showSettingsSheet: Bool = false

    var body: some View {
        NavigationSplitView {
            sidebarContent
        } detail: {
            VStack(spacing: 0) {
                if case .offline(let reason) = client.connectionState {
                    offlineBanner(reason: reason)
                } else if client.connectionState == .offlinePreview {
                    previewBanner
                }

                workspaceContent
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .background(StudioPalette.canvas)
            .toolbar {
                ToolbarItemGroup(placement: .automatic) {
                    expertProfileControl
                    connectionPill
                    Button {
                        showSettingsSheet = true
                    } label: {
                        Label("Server", systemImage: "gearshape")
                    }
                }
            }
        }
        .navigationSplitViewStyle(.balanced)
        .sheet(isPresented: $showSettingsSheet) {
            ServerSettingsSheet(client: client)
        }
        .task {
            await client.fetchHealth()
        }
    }

    private var sidebarContent: some View {
        List(selection: Binding<StudioWorkspace?>(
            get: { selectedWorkspace },
            set: { next in
                if let next {
                    selectedWorkspace = next
                }
            }
        )) {
            Section("Workspaces") {
                ForEach(StudioWorkspace.allCases) { workspace in
                    NavigationLink(value: workspace) {
                        HStack {
                            Label(workspace.title, systemImage: workspace.symbol)
                            Spacer()
                            Text("⌘\(workspace.rawValue)")
                                .font(.system(size: 10, weight: .medium, design: .monospaced))
                                .foregroundStyle(StudioPalette.inkMuted)
                        }
                    }
                }
            }

            Section("Expert Identity") {
                VStack(alignment: .leading, spacing: 6) {
                    Text(client.expertId)
                        .font(.system(size: 12, weight: .semibold, design: .monospaced))
                    Text(ExpertRoleOption(rawValue: client.expertRole)?.displayName ?? client.expertRole)
                        .font(.system(size: 11))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                .padding(.vertical, 4)
            }
        }
        .listStyle(.sidebar)
        .navigationTitle("Sora Labs")
        .frame(minWidth: 215)
    }

    @ViewBuilder
    private var workspaceContent: some View {
        switch selectedWorkspace {
        case .swipeArena:
            SwipeArenaView(client: client)
        case .leaderboard:
            LeaderboardView(client: client)
        case .moodboard:
            MoodboardView(client: client)
        case .extractor:
            ExtractorView(client: client)
        case .verifier:
            VerifierView(client: client)
        case .evolution:
            EvolutionLauncherView(client: client)
        }
    }

    private var expertProfileControl: some View {
        Menu {
            ForEach(ExpertRoleOption.allCases) { role in
                Button {
                    client.expertRole = role.rawValue
                } label: {
                    HStack {
                        Text(role.displayName)
                        if client.expertRole == role.rawValue {
                            Image(systemName: "checkmark")
                        }
                    }
                }
            }
            Divider()
            Button("Edit Expert ID & Server…") {
                showSettingsSheet = true
            }
        } label: {
            Label(
                "\(client.expertId) · \(ExpertRoleOption(rawValue: client.expertRole)?.displayName ?? client.expertRole)",
                systemImage: "person.crop.circle"
            )
            .font(.system(size: 12))
        }
    }

    private var connectionPill: some View {
        let dotColor: Color = switch client.connectionState {
        case .connected:
            StudioPalette.emerald
        case .checking, .offlinePreview:
            StudioPalette.amber
        case .offline:
            StudioPalette.red
        case .idle:
            StudioPalette.inkMuted
        }

        return Button {
            Task { await client.fetchHealth() }
        } label: {
            HStack(spacing: 6) {
                Circle()
                    .fill(dotColor)
                    .frame(width: 8, height: 8)
                Text(client.connectionState.statusLabel)
                    .font(.system(size: 11, weight: .semibold, design: .monospaced))
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 4)
            .background(StudioPalette.panel, in: Capsule())
            .overlay(Capsule().strokeBorder(StudioPalette.hairline, lineWidth: 1))
        }
        .buttonStyle(.plain)
        .help("Click to re-check Sora Lab daemon health")
    }

    private func offlineBanner(reason: String) -> some View {
        HStack(spacing: 12) {
            Image(systemName: "bolt.slash.fill")
                .foregroundStyle(StudioPalette.amber)
            VStack(alignment: .leading, spacing: 2) {
                Text("Sora Lab daemon is not running at \(client.serverURL)")
                    .font(.system(size: 12, weight: .semibold))
                Text("Start `node eval/sora-lab/server.mjs` or retry connection. (\(reason))")
                    .font(.system(size: 11))
                    .foregroundStyle(StudioPalette.inkMuted)
                    .lineLimit(1)
            }
            Spacer()
            Button("Retry") {
                Task { await client.fetchHealth() }
            }
            .buttonStyle(.borderedProminent)
            .tint(StudioPalette.accent)

            Button("Offline Preview") {
                client.enableOfflinePreview()
            }
            .buttonStyle(.bordered)

            Button("Server Settings") {
                showSettingsSheet = true
            }
            .buttonStyle(.bordered)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 10)
        .background(StudioPalette.amber.opacity(0.12))
        .overlay(Rectangle().frame(height: 1).foregroundStyle(StudioPalette.amber.opacity(0.3)), alignment: .bottom)
    }

    private var previewBanner: some View {
        HStack(spacing: 12) {
            Image(systemName: "eye.fill")
                .foregroundStyle(StudioPalette.amber)
            Text("Offline Preview Mode — displaying built-in sample fixtures until the live daemon connects.")
                .font(.system(size: 12, weight: .medium))
            Spacer()
            Button("Connect Live Daemon") {
                Task { await client.fetchHealth() }
            }
            .buttonStyle(.bordered)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 8)
        .background(StudioPalette.panel)
        .overlay(Rectangle().frame(height: 1).foregroundStyle(StudioPalette.hairline), alignment: .bottom)
    }
}

struct ServerSettingsSheet: View {
    @Bindable var client: LabAPIClient
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack {
                Text("Sora Labs Connection & Expert Profile")
                    .font(.system(size: 17, weight: .semibold))
                Spacer()
                Button("Done") {
                    dismiss()
                }
                .keyboardShortcut(.defaultAction)
            }

            Form {
                Section("Daemon Endpoint") {
                    TextField("Server URL", text: $client.serverURL)
                        .font(.system(size: 12, design: .monospaced))
                    SecureField("LAN PIN (optional)", text: $client.lanPin)
                        .font(.system(size: 12, design: .monospaced))
                }

                Section("Expert Identity") {
                    TextField("Expert ID", text: $client.expertId)
                        .font(.system(size: 12, design: .monospaced))
                    Picker("Role", selection: $client.expertRole) {
                        ForEach(ExpertRoleOption.allCases) { option in
                            Text(option.displayName).tag(option.rawValue)
                        }
                    }
                }
            }
            .formStyle(.grouped)

            HStack {
                Text(client.connectionState.statusLabel)
                    .font(.system(size: 12, design: .monospaced))
                    .foregroundStyle(StudioPalette.inkMuted)
                Spacer()
                Button("Test Connection") {
                    Task { await client.fetchHealth() }
                }
                .buttonStyle(.borderedProminent)
                .tint(StudioPalette.accent)
            }
        }
        .padding(20)
        .frame(width: 480, height: 340)
        .background(StudioPalette.canvas)
    }
}
