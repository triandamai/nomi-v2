import SoraLabsCore
import SwiftUI

@main
struct SoraLabsApp: App {
    @State private var client = LabAPIClient()
    @State private var selectedWorkspace: StudioWorkspace = .swipeArena

    var body: some Scene {
        WindowGroup("Sora Labs") {
            RootWorkspaceView(client: client, selectedWorkspace: $selectedWorkspace)
                .preferredColorScheme(.dark)
                .frame(minWidth: 1080, minHeight: 720)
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
        }
    }
}
