import Shared
import SwiftUI
import UIKit
#if canImport(GoogleSignIn)
import GoogleSignIn

private final class NativeGoogleSignInProvider: NSObject, IosGoogleSignInProvider {
    func signIn(
        hashedNonce: String,
        onResult: @escaping (String?, KotlinBoolean, String?) -> Void
    ) {
        DispatchQueue.main.async {
            guard let scene = UIApplication.shared.connectedScenes
                .compactMap({ $0 as? UIWindowScene })
                .first(where: { $0.activationState == .foregroundActive }),
                  let rootViewController = scene.windows.first(where: { $0.isKeyWindow })?.rootViewController
            else {
                onResult(nil, false, "Unable to find a window to present Google Sign-In.")
                return
            }

            GIDSignIn.sharedInstance.signIn(
                withPresenting: rootViewController,
                hint: nil,
                additionalScopes: nil,
                nonce: hashedNonce.isEmpty ? nil : hashedNonce
            ) { result, error in
                if let nsError = error as NSError?,
                   nsError.domain == kGIDSignInErrorDomain,
                   nsError.code == GIDSignInError.canceled.rawValue {
                    onResult(nil, true, nil)
                    return
                }
                if let error {
                    onResult(nil, false, error.localizedDescription)
                    return
                }
                guard let idToken = result?.user.idToken?.tokenString, !idToken.isEmpty else {
                    onResult(nil, false, "Google Sign-In returned no ID token.")
                    return
                }
                onResult(idToken, false, nil)
            }
        }
    }
}
#endif

@main
struct iOSApp: App {
    @Environment(\.scenePhase) private var scenePhase

    init() {
        #if canImport(GoogleSignIn)
        IosGoogleSignInBridge.shared.provider = NativeGoogleSignInProvider()
        #endif
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
                #if canImport(GoogleSignIn)
                .onOpenURL { url in
                    GIDSignIn.sharedInstance.handle(url)
                }
                #endif
                .onChange(of: scenePhase) { _, phase in
                    MainViewControllerKt.setAppForeground(foreground: phase == .active)
                }
        }
    }
}
