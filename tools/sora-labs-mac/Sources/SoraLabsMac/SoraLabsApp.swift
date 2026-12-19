import SoraLabsCore
import SwiftUI

@main
struct SoraLabsApp: App {
    @AppStorage("soraAppearance") private var appearanceRaw: String = NomiAppearance.system.rawValue
    @State private var client: LabAPIClient
    @State private var selectedWorkspace: StudioWorkspace = .vote

    init() {
        let labClient = LabAPIClient()
        labClient.loadDefaultSession()
        _client = State(initialValue: labClient)
    }

    private var appearance: NomiAppearance {
        NomiAppearance(rawValue: appearanceRaw) ?? .system
    }

    var body: some Scene {
        WindowGroup("Sora Labs") {
            RootWorkspaceView(
                client: client,
                selectedWorkspace: $selectedWorkspace,
                appearanceRaw: $appearanceRaw
            )
            .preferredColorScheme(appearance.colorScheme)
            .frame(minWidth: 1020, minHeight: 680)
        }
        .defaultSize(width: 1360, height: 860)
        .commands {
            CommandMenu("Workspaces") {
                ForEach(StudioWorkspace.allCases) { workspace in
                    Button(workspace.title) {
                        selectedWorkspace = workspace
                    }
                    .keyboardShortcut(workspace.shortcutDigit, modifiers: .command)
                }
            }

            CommandMenu("Appearance") {
                ForEach(NomiAppearance.allCases) { option in
                    Button {
                        appearanceRaw = option.rawValue
                    } label: {
                        HStack {
                            Text(option.label)
                            if appearance == option {
                                Image(systemName: "checkmark")
                            }
                        }
                    }
                }
            }
        }
    }
}
