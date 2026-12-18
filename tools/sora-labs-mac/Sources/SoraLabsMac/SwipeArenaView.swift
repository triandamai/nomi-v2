import AppKit
import SoraLabsCore
import SwiftUI

private enum DragStampDirection: Equatable {
    case left
    case right
    case up

    func label(for mode: DeckMode) -> String {
        switch (mode, self) {
        case (.duel, .left):
            return "PREFER LEFT"
        case (.duel, .right):
            return "PREFER RIGHT"
        case (.duel, .up):
            return "SUPER LIKE"
        case (.triage, .left):
            return "REJECT"
        case (.triage, .right):
            return "APPROVE"
        case (.triage, .up):
            return "SUPER LIKE"
        }
    }

    var color: Color {
        switch self {
        case .left:
            return StudioPalette.red
        case .right:
            return StudioPalette.emerald
        case .up:
            return StudioPalette.accent
        }
    }
}

struct SwipeArenaView: View {
    let client: LabAPIClient

    @State private var mode: DeckMode = .duel
    @State private var pairs: [DeckPair] = []
    @State private var cards: [DeckCard] = []
    @State private var currentIndex: Int = 0
    @State private var selectedReasons: Set<VoteReasonTag> = []
    @State private var dragOffset: CGSize = .zero
    @State private var activeThreshold: DragStampDirection?
    @State private var isLoading: Bool = false
    @State private var statusBanner: String?
    @State private var showInspectorSheet: Bool = false
    @State private var voteCountSession: Int = 0
    @FocusState private var arenaFocused: Bool

    private let horizontalThreshold: CGFloat = 120
    private let verticalThreshold: CGFloat = -100
    private let springPhysics = Animation.spring(response: 0.32, dampingFraction: 0.78)

    var body: some View {
        VStack(spacing: 16) {
            arenaHeader
            reasonTagBar

            ZStack {
                if isLoading {
                    ProgressView("Loading deck…")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if mode == .duel {
                    duelStage
                } else {
                    triageStage
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)

            actionFooter
        }
        .padding(20)
        .background(StudioPalette.canvas)
        .focusable()
        .focused($arenaFocused)
        .onKeyPress(.leftArrow) {
            triggerKeyboardVote(.left)
            return .handled
        }
        .onKeyPress(.rightArrow) {
            triggerKeyboardVote(.right)
            return .handled
        }
        .onKeyPress(.upArrow) {
            triggerKeyboardVote(.up)
            return .handled
        }
        .onKeyPress(.downArrow) {
            skipCurrent()
            return .handled
        }
        .onKeyPress(.space) {
            showInspectorSheet = true
            return .handled
        }
        .sheet(isPresented: $showInspectorSheet) {
            inspectorSheetContent
        }
        .task(id: mode) {
            await loadDeck()
            arenaFocused = true
        }
    }

    private var arenaHeader: some View {
        HStack(spacing: 12) {
            Picker("Arena Mode", selection: $mode) {
                ForEach(DeckMode.allCases) { item in
                    Text(item.title).tag(item)
                }
            }
            .pickerStyle(.segmented)
            .frame(width: 320)

            Spacer()

            if let statusBanner {
                Text(statusBanner)
                    .font(.system(size: 12, weight: .medium))
                    .foregroundStyle(StudioPalette.inkMuted)
                    .transition(.opacity)
            }

            Label("\(remainingCount) left", systemImage: "square.stack.3d.up")
                .font(.system(size: 12, weight: .semibold, design: .monospaced))
                .monospacedDigit()
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(StudioPalette.panel, in: Capsule())
                .overlay(Capsule().strokeBorder(StudioPalette.hairline, lineWidth: 1))

            Label("\(voteCountSession) voted", systemImage: "checkmark.circle")
                .font(.system(size: 12, weight: .semibold, design: .monospaced))
                .monospacedDigit()
                .foregroundStyle(StudioPalette.emerald)
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(StudioPalette.emerald.opacity(0.12), in: Capsule())

            Button {
                Task { await loadDeck() }
            } label: {
                Label("Reload", systemImage: "arrow.clockwise")
            }
            .buttonStyle(.bordered)
        }
    }

    private var reasonTagBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                Text("Reason Tags:")
                    .font(.system(size: 11, weight: .semibold))
                    .foregroundStyle(StudioPalette.inkMuted)

                ForEach(VoteReasonTag.allCases) { tag in
                    let isSelected = selectedReasons.contains(tag)
                    Button {
                        if isSelected {
                            selectedReasons.remove(tag)
                        } else {
                            selectedReasons.insert(tag)
                        }
                    } label: {
                        HStack(spacing: 5) {
                            Image(systemName: isSelected ? "checkmark.circle.fill" : "tag")
                                .font(.system(size: 11))
                            Text(tag.rawValue)
                                .font(.system(size: 11, weight: .medium, design: .monospaced))
                        }
                        .padding(.horizontal, 10)
                        .padding(.vertical, 5)
                        .foregroundStyle(isSelected ? StudioPalette.ink : StudioPalette.inkMuted)
                        .background(
                            isSelected ? StudioPalette.accent.opacity(0.28) : StudioPalette.panel,
                            in: Capsule()
                        )
                        .overlay(
                            Capsule().strokeBorder(
                                isSelected ? StudioPalette.accent : StudioPalette.hairline,
                                lineWidth: 1
                            )
                        )
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }

    @ViewBuilder
    private var duelStage: some View {
        if let pair = currentPair {
            VStack(spacing: 14) {
                if let prompt = pair.prompt, !prompt.isEmpty {
                    HStack(spacing: 10) {
                        if let scenarioId = pair.scenarioId {
                            Text(scenarioId)
                                .font(.system(size: 11, weight: .bold, design: .monospaced))
                                .padding(.horizontal, 8)
                                .padding(.vertical, 3)
                                .background(StudioPalette.accent.opacity(0.2), in: Capsule())
                        }
                        Text(prompt)
                            .font(.system(size: 13))
                            .foregroundStyle(StudioPalette.ink)
                            .lineLimit(2)
                        Spacer()
                        Button {
                            showInspectorSheet = true
                        } label: {
                            Label("Zoom Compare", systemImage: "arrow.up.left.and.arrow.down.right")
                                .font(.system(size: 12))
                        }
                        .buttonStyle(.bordered)
                    }
                    .studioCard(padding: 12)
                }

                ZStack {
                    HStack(spacing: 16) {
                        duelCandidatePane(card: pair.left, sideTitle: "LEFT", action: {
                            commitDuelVote(pair: pair, direction: .left)
                        })
                        duelCandidatePane(card: pair.right, sideTitle: "RIGHT", action: {
                            commitDuelVote(pair: pair, direction: .right)
                        })
                    }

                    stampOverlay
                }
                .offset(dragOffset)
                .rotationEffect(.degrees(Double(dragOffset.width) / 36.0))
                .gesture(swipeDragGesture)
            }
        } else {
            emptyDeckView(title: "All Duel Pairs Reviewed")
        }
    }

    private func duelCandidatePane(card: DeckCard, sideTitle: String, action: @escaping () -> Void) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text(sideTitle)
                    .font(.system(size: 10, weight: .bold, design: .monospaced))
                    .foregroundStyle(StudioPalette.inkMuted)
                Text(card.title)
                    .font(.system(size: 14, weight: .semibold))
                    .lineLimit(1)
                Spacer()
                if let diag = card.diagnosticsCount {
                    Text("\(diag) diag")
                        .font(.system(size: 11, design: .monospaced))
                        .foregroundStyle(diag == 0 ? StudioPalette.emerald : StudioPalette.amber)
                }
                if let adherence = card.adherenceScore {
                    Text("\(Int((adherence * 100).rounded()))%")
                        .font(.system(size: 11, weight: .semibold, design: .monospaced))
                        .monospacedDigit()
                        .foregroundStyle(StudioPalette.inkMuted)
                }
            }

            RenderPreviewCanvas(
                title: card.title,
                subtitle: card.subtitle,
                imageURL: card.imageURL,
                imageBase64: card.imageBase64,
                groundHex: card.groundHex,
                accentHex: card.accentHex,
                mode: card.mode,
                tags: card.tags,
                height: 360
            )
            .contentShape(Rectangle())
            .onTapGesture {
                showInspectorSheet = true
            }

            HStack {
                if let vertical = card.vertical {
                    Text(vertical)
                        .font(.system(size: 11, design: .monospaced))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                Spacer()
                Button("Choose \(sideTitle.capitalized)", action: action)
                    .buttonStyle(.borderedProminent)
                    .tint(sideTitle == "LEFT" ? StudioPalette.panel : StudioPalette.accent)
            }
        }
        .studioCard(padding: 14)
    }

    @ViewBuilder
    private var triageStage: some View {
        if let card = currentTriageCard {
            ZStack {
                VStack(alignment: .leading, spacing: 14) {
                    HStack {
                        VStack(alignment: .leading, spacing: 4) {
                            HStack(spacing: 8) {
                                Text(card.title)
                                    .font(.system(size: 18, weight: .semibold))
                                if let tier = card.tier {
                                    TierBadge(tier: tier)
                                }
                            }
                            if let subtitle = card.subtitle {
                                Text(subtitle)
                                    .font(.system(size: 13))
                                    .foregroundStyle(StudioPalette.inkMuted)
                            }
                        }
                        Spacer()
                        Button {
                            showInspectorSheet = true
                        } label: {
                            Label("Inspect", systemImage: "magnifyingglass")
                        }
                        .buttonStyle(.bordered)
                    }

                    RenderPreviewCanvas(
                        title: card.title,
                        subtitle: card.subtitle,
                        imageURL: card.imageURL,
                        imageBase64: card.imageBase64,
                        groundHex: card.groundHex,
                        accentHex: card.accentHex,
                        mode: card.mode,
                        tags: card.tags,
                        height: 360
                    )

                    if let prompt = card.prompt, !prompt.isEmpty {
                        Text(prompt)
                            .font(.system(size: 12))
                            .foregroundStyle(StudioPalette.inkMuted)
                    }
                }
                .studioCard(padding: 18)
                .frame(maxWidth: 680)

                stampOverlay
            }
            .offset(dragOffset)
            .rotationEffect(.degrees(Double(dragOffset.width) / 24.0))
            .gesture(swipeDragGesture)
        } else {
            emptyDeckView(title: "All Reference Cards Triaged")
        }
    }

    @ViewBuilder
    private var stampOverlay: some View {
        if let stamp = computedStampDirection {
            let progress = stampStrength
            Text(stamp.label(for: mode))
                .font(.system(size: 26, weight: .black, design: .monospaced))
                .tracking(2)
                .padding(.horizontal, 20)
                .padding(.vertical, 10)
                .foregroundStyle(stamp.color)
                .background(StudioPalette.canvas.opacity(0.85), in: RoundedRectangle(cornerRadius: 12))
                .overlay(
                    RoundedRectangle(cornerRadius: 12)
                        .strokeBorder(stamp.color, lineWidth: 3)
                )
                .scaleEffect(0.88 + (0.14 * progress))
                .opacity(Double(progress))
                .allowsHitTesting(false)
        }
    }

    private var actionFooter: some View {
        HStack(spacing: 12) {
            Button {
                triggerKeyboardVote(.left)
            } label: {
                Label(mode == .duel ? "Prefer Left (←)" : "Reject (←)", systemImage: "xmark.circle")
            }
            .buttonStyle(.bordered)
            .tint(StudioPalette.red)
            .disabled(remainingCount == 0)

            Button {
                skipCurrent()
            } label: {
                Label("Skip / Tie (↓)", systemImage: "forward")
            }
            .buttonStyle(.bordered)
            .disabled(remainingCount == 0)

            Button {
                triggerKeyboardVote(.up)
            } label: {
                Label("Super Like (↑)", systemImage: "star.fill")
            }
            .buttonStyle(.bordered)
            .tint(StudioPalette.accent)
            .disabled(remainingCount == 0)

            Button {
                triggerKeyboardVote(.right)
            } label: {
                Label(mode == .duel ? "Prefer Right (→)" : "Approve (→)", systemImage: "checkmark.circle.fill")
            }
            .buttonStyle(.borderedProminent)
            .tint(StudioPalette.emerald)
            .disabled(remainingCount == 0)

            Spacer()

            Button {
                showInspectorSheet = true
            } label: {
                Label("Space · Full Inspector", systemImage: "viewfinder")
            }
            .buttonStyle(.bordered)
            .disabled(remainingCount == 0)
        }
    }

    @ViewBuilder
    private var inspectorSheetContent: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack {
                Text(mode == .duel ? "Zoomed Side-by-Side Compare" : "Reference Card Inspector")
                    .font(.system(size: 18, weight: .semibold))
                Spacer()
                Button("Close") {
                    showInspectorSheet = false
                }
                .keyboardShortcut(.cancelAction)
            }

            if mode == .duel, let pair = currentPair {
                if let prompt = pair.prompt {
                    Text(prompt)
                        .font(.system(size: 13))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                HStack(spacing: 16) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("LEFT · \(pair.left.title)")
                            .font(.system(size: 13, weight: .semibold))
                        RenderPreviewCanvas(
                            title: pair.left.title,
                            subtitle: pair.left.subtitle,
                            imageURL: pair.left.imageURL,
                            imageBase64: pair.left.imageBase64,
                            groundHex: pair.left.groundHex,
                            accentHex: pair.left.accentHex,
                            mode: pair.left.mode,
                            tags: pair.left.tags,
                            height: 460
                        )
                    }
                    VStack(alignment: .leading, spacing: 8) {
                        Text("RIGHT · \(pair.right.title)")
                            .font(.system(size: 13, weight: .semibold))
                        RenderPreviewCanvas(
                            title: pair.right.title,
                            subtitle: pair.right.subtitle,
                            imageURL: pair.right.imageURL,
                            imageBase64: pair.right.imageBase64,
                            groundHex: pair.right.groundHex,
                            accentHex: pair.right.accentHex,
                            mode: pair.right.mode,
                            tags: pair.right.tags,
                            height: 460
                        )
                    }
                }
            } else if let card = currentTriageCard {
                RenderPreviewCanvas(
                    title: card.title,
                    subtitle: card.subtitle,
                    imageURL: card.imageURL,
                    imageBase64: card.imageBase64,
                    groundHex: card.groundHex,
                    accentHex: card.accentHex,
                    mode: card.mode,
                    tags: card.tags,
                    height: 480
                )
            }
        }
        .padding(24)
        .frame(minWidth: 960, minHeight: 620)
        .background(StudioPalette.canvas)
    }

    private func emptyDeckView(title: String) -> some View {
        VStack(spacing: 12) {
            Image(systemName: "checkmark.seal.fill")
                .font(.system(size: 40))
                .foregroundStyle(StudioPalette.emerald)
            Text(title)
                .font(.system(size: 18, weight: .semibold))
            Text("Reload to pull fresh pairs or switch arena modes.")
                .font(.system(size: 13))
                .foregroundStyle(StudioPalette.inkMuted)
            Button("Reload Deck") {
                Task { await loadDeck() }
            }
            .buttonStyle(.borderedProminent)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private var swipeDragGesture: some Gesture {
        DragGesture(minimumDistance: 6)
            .onChanged { value in
                dragOffset = value.translation
                let crossed = thresholdDirection(for: value.translation)
                if let crossed, crossed != activeThreshold {
                    activeThreshold = crossed
                    NSHapticFeedbackManager.defaultPerformer.perform(.alignment, performanceTime: .now)
                } else if crossed == nil {
                    activeThreshold = nil
                }
            }
            .onEnded { value in
                if let direction = thresholdDirection(for: value.translation) {
                    performFlingAndCommit(direction)
                } else {
                    withAnimation(springPhysics) {
                        dragOffset = .zero
                    }
                }
                activeThreshold = nil
            }
    }

    private var currentPair: DeckPair? {
        guard currentIndex >= 0, currentIndex < pairs.count else { return nil }
        return pairs[currentIndex]
    }

    private var currentTriageCard: DeckCard? {
        guard currentIndex >= 0, currentIndex < cards.count else { return nil }
        return cards[currentIndex]
    }

    private var remainingCount: Int {
        switch mode {
        case .duel:
            return max(0, pairs.count - currentIndex)
        case .triage:
            return max(0, cards.count - currentIndex)
        }
    }

    private var computedStampDirection: DragStampDirection? {
        if dragOffset.height < -40 && abs(dragOffset.height) > abs(dragOffset.width) {
            return .up
        }
        if dragOffset.width > 32 {
            return .right
        }
        if dragOffset.width < -32 {
            return .left
        }
        return nil
    }

    private var stampStrength: CGFloat {
        guard let dir = computedStampDirection else { return 0 }
        switch dir {
        case .left, .right:
            return min(1.0, abs(dragOffset.width) / horizontalThreshold)
        case .up:
            return min(1.0, abs(dragOffset.height) / abs(verticalThreshold))
        }
    }

    private func thresholdDirection(for translation: CGSize) -> DragStampDirection? {
        if translation.height < verticalThreshold && abs(translation.height) > abs(translation.width) {
            return .up
        }
        if translation.width > horizontalThreshold {
            return .right
        }
        if translation.width < -horizontalThreshold {
            return .left
        }
        return nil
    }

    private func triggerKeyboardVote(_ direction: DragStampDirection) {
        guard remainingCount > 0 else { return }
        NSHapticFeedbackManager.defaultPerformer.perform(.alignment, performanceTime: .now)
        performFlingAndCommit(direction)
    }

    private func performFlingAndCommit(_ direction: DragStampDirection) {
        let flingTarget: CGSize
        switch direction {
        case .left:
            flingTarget = CGSize(width: -720, height: 40)
        case .right:
            flingTarget = CGSize(width: 720, height: 40)
        case .up:
            flingTarget = CGSize(width: 0, height: -540)
        }

        withAnimation(springPhysics) {
            dragOffset = flingTarget
        }

        if mode == .duel, let pair = currentPair {
            commitDuelVote(pair: pair, direction: direction)
        } else if mode == .triage, let card = currentTriageCard {
            commitTriageVote(card: card, direction: direction)
        }

        Task {
            try? await Task.sleep(for: .milliseconds(160))
            dragOffset = .zero
            currentIndex += 1
        }
    }

    private func skipCurrent() {
        guard remainingCount > 0 else { return }
        if mode == .duel, let pair = currentPair {
            let payload = VotePayload(
                mode: mode.rawValue,
                targetId: pair.id,
                decision: .tie,
                reasonTags: selectedReasons.map(\.rawValue),
                expertId: client.expertId,
                expertRole: client.expertRole
            )
            submitVoteAsync(payload, label: "Skipped (tie)")
        } else {
            statusBanner = "Skipped card"
        }
        currentIndex += 1
    }

    private func commitDuelVote(pair: DeckPair, direction: DragStampDirection) {
        let decision: VoteDecision
        let winnerId: String?
        let loserId: String?

        switch direction {
        case .left:
            decision = .preferLeft
            winnerId = pair.left.id
            loserId = pair.right.id
        case .right:
            decision = .preferRight
            winnerId = pair.right.id
            loserId = pair.left.id
        case .up:
            decision = .superLike
            winnerId = pair.right.id
            loserId = pair.left.id
        }

        let payload = VotePayload(
            mode: DeckMode.duel.rawValue,
            targetId: pair.id,
            decision: decision,
            winnerId: winnerId,
            loserId: loserId,
            reasonTags: selectedReasons.map(\.rawValue),
            expertId: client.expertId,
            expertRole: client.expertRole
        )
        submitVoteAsync(payload, label: direction.label(for: .duel))
    }

    private func commitTriageVote(card: DeckCard, direction: DragStampDirection) {
        let decision: VoteDecision
        switch direction {
        case .left:
            decision = .reject
        case .right:
            decision = .approve
        case .up:
            decision = .superLike
        }

        let payload = VotePayload(
            mode: DeckMode.triage.rawValue,
            targetId: card.id,
            decision: decision,
            winnerId: direction == .left ? nil : card.id,
            loserId: direction == .left ? card.id : nil,
            reasonTags: selectedReasons.map(\.rawValue),
            expertId: client.expertId,
            expertRole: client.expertRole
        )
        submitVoteAsync(payload, label: direction.label(for: .triage))
    }

    private func submitVoteAsync(_ payload: VotePayload, label: String) {
        voteCountSession += 1
        selectedReasons.removeAll()

        if client.connectionState == .offlinePreview {
            statusBanner = "Preview recorded: \(label)"
            return
        }

        Task {
            do {
                _ = try await client.submitVote(payload)
                statusBanner = "Recorded: \(label)"
            } catch {
                statusBanner = "Vote failed: \(error.localizedDescription)"
            }
        }
    }

    private func loadDeck() async {
        isLoading = true
        defer { isLoading = false }
        currentIndex = 0
        dragOffset = .zero

        if client.connectionState == .offlinePreview {
            let fixture = mode == .duel ? SampleFixtures.duelDeck : SampleFixtures.triageDeck
            pairs = fixture.pairs
            cards = fixture.cards
            statusBanner = "Preview deck loaded"
            return
        }

        do {
            let deck = try await client.fetchDeck(mode: mode)
            pairs = deck.pairs
            cards = deck.cards
            statusBanner = nil
        } catch {
            pairs = []
            cards = []
            statusBanner = error.localizedDescription
        }
    }
}
