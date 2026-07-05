import SwiftUI

@main
struct RelayApp: App {
    @State private var connection = RelayConnection()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environment(connection)
                .preferredColorScheme(.dark)
        }
    }
}
