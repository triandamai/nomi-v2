import AppKit
import SoraLabsCore
import SwiftUI

private enum SwipeDirection: Equatable {
    case left
    case right
    case up
}

struct SwipeArenaView: View {
    let client: LabAPIClient
    var onOpenRankings: (() -> Void)? = nil

    @State private var deckMode: DeckMode = .duel
    @State private var pairs: [DeckPair] = []
    @State private var cards: [DeckCard] = []
    @State private var currentIndex: Int = 0
    @State private var selectedVertical: String = "all"
    @State private var discoveredVerticals: Set<String> = []
    @State private var selectedReasons: Set<VoteReasonTag> = []
    @State private var dragOffset: CGSize = .zero
    @State private var isTransitioningCard: Bool = false
    @State private var isLoading: Bool = false
    @State private var loadError: String?
    @State private var feedbackToast: FeedbackToast?
    @State private var toastDismissTask: Task<Void, Never>?
    @State private var showReasons: Bool = false
    @State private var hoveredDuelSide: SwipeDirection?
    @State private var kothLineup: [DeckCard] = []
    @State private var kothKing: DeckCard?
    @State private var kothChallengerIndex: Int = 1
    @State private var kothKingStreak: Int = 0
    @State private var kothWinsByCard: [String: Int] = [:]
    @State private var kothHistory: [(king: String, challenger: String, winner: String)] = []
    @FocusState private var isFocused: Bool

    private let dragRevealThreshold: CGFloat = 36
    private let dragCommitThreshold: CGFloat = 110
    private let springAnimation = Animation.spring(response: 0.30, dampingFraction: 0.80)

    private struct FeedbackToast: Equatable {
        let message: String
        let tone: NomiPillTone
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 18) {
                headerSection
                controlsRow

                if let loadError {
                    errorBanner(loadError)
                }

                stageSection
                    .frame(maxWidth: .infinity, minHeight: 480)

                if remainingCount > 0 && !isLoading {
                    actionDock
                    reasonsDisclosureRow
                }
            }
            .padding(24)
            .frame(maxWidth: 1220)
            .frame(maxWidth: .infinity)
        }
        .background(NomiPalette.bg)
        .focusable()
        .focusEffectDisabled()
        .focused($isFocused)
        .onKeyPress(.leftArrow) {
            handleKeyVote(.left)
        }
        .onKeyPress(.rightArrow) {
            handleKeyVote(.right)
        }
        .onKeyPress(.downArrow) {
            handleKeyDown()
        }
        .onKeyPress(.upArrow) {
            handleKeyUp()
        }
        .task(id: deckTaskKey) {
            await loadDeck()
            isFocused = true
        }
        .onDisappear {
            toastDismissTask?.cancel()
        }
    }

    private var deckTaskKey: String {
        "\(deckMode.rawValue)|\(selectedVertical)|\(client.connectionState == .offlinePreview)"
    }

    private var headerSection: some View {
        NomiSectionHeader(
            title: "Vote on designs",
            subtitle: "Compare generated screens side by side, or curate the reference library."
        ) {
            HStack(spacing: 8) {
                if let feedbackToast {
                    NomiPill(
                        text: feedbackToast.message,
                        icon: feedbackToast.tone == .danger ? "exclamationmark.circle" : "checkmark",
                        tone: feedbackToast.tone
                    )
                    .transition(.opacity.combined(with: .scale(scale: 0.96)))
                }

                if deckMode == .golden10 {
                    if kothLineup.count >= 2 && kothChallengerIndex < kothLineup.count {
                        NomiPill(
                            text: "Challenger \(kothChallengerIndex + 1) of \(kothLineup.count)",
                            tone: .accent
                        )
                        NomiPill(
                            text: "\(remainingCount) left",
                            tone: .neutral
                        )
                    } else if kothLineup.count >= 2 {
                        NomiPill(
                            text: "Champion crowned",
                            icon: "trophy",
                            tone: .accent
                        )
                    } else {
                        NomiPill(
                            text: "0 left",
                            tone: .neutral
                        )
                    }
                } else {
                    NomiPill(
                        text: "\(remainingCount) left",
                        tone: .neutral
                    )
                }

                Button {
                    Task { await loadDeck() }
                } label: {
                    Image(systemName: "arrow.clockwise")
                }
                .buttonStyle(NomiButtonStyle(variant: .ghost, size: .compact))
                .accessibilityLabel("Reload deck")
                .help("Reload deck")

                if let onOpenRankings {
                    Button("See rankings") {
                        onOpenRankings()
                    }
                    .buttonStyle(NomiButtonStyle(variant: .ghost, size: .compact))
                }
            }
        }
    }

    private var controlsRow: some View {
        HStack(spacing: 12) {
            modeSwitcher

            if deckMode == .triage {
                verticalFilterMenu
            }

            Spacer()
        }
    }

    private var modeSwitcher: some View {
        HStack(spacing: 3) {
            ForEach(DeckMode.allCases) { mode in
                let isSelected = deckMode == mode
                Button {
                    guard deckMode != mode else { return }
                    withAnimation(.easeOut(duration: 0.18)) {
                        deckMode = mode
                        selectedVertical = "all"
                        dragOffset = .zero
                        hoveredDuelSide = nil
                    }
                } label: {
                    Text(mode.plainTitle)
                        .font(.system(size: 13, weight: isSelected ? .semibold : .medium))
                        .foregroundStyle(isSelected ? NomiPalette.text : NomiPalette.text2)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 6)
                        .background(
                            isSelected ? NomiPalette.surface : .clear,
                            in: Capsule()
                        )
                        .overlay(
                            Capsule().strokeBorder(
                                isSelected ? NomiPalette.borderStrong : .clear,
                                lineWidth: 1
                            )
                        )
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
            }
        }
        .padding(3)
        .background(NomiPalette.surface2, in: Capsule())
        .overlay(Capsule().strokeBorder(NomiPalette.border, lineWidth: 1))
    }

    private var verticalFilterMenu: some View {
        Menu {
            Button {
                selectedVertical = "all"
            } label: {
                HStack {
                    Text("All styles")
                    if selectedVertical == "all" {
                        Image(systemName: "checkmark")
                    }
                }
            }

            if !sortedVerticals.isEmpty {
                Divider()
                ForEach(sortedVerticals, id: \.self) { vertical in
                    Button {
                        selectedVertical = vertical
                    } label: {
                        HStack {
                            Text(vertical)
                            if selectedVertical == vertical {
                                Image(systemName: "checkmark")
                            }
                        }
                    }
                }
            }
        } label: {
            HStack(spacing: 6) {
                Text(selectedVertical == "all" ? "All styles" : selectedVertical)
                    .font(.system(size: 12, weight: .medium))
                    .foregroundStyle(NomiPalette.text)
                Image(systemName: "chevron.down")
                    .font(.system(size: 10, weight: .semibold))
                    .foregroundStyle(NomiPalette.text3)
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 7)
            .background(NomiPalette.surface, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    .strokeBorder(NomiPalette.border, lineWidth: 1)
            )
        }
        .menuStyle(.borderlessButton)
        .fixedSize()
    }

    private func errorBanner(_ message: String) -> some View {
        HStack(spacing: 10) {
            Image(systemName: "exclamationmark.triangle")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(NomiPalette.warn)
            Text(message)
                .font(.system(size: 13))
                .foregroundStyle(NomiPalette.text)
            Spacer()
            Button("Try again") {
                Task { await loadDeck() }
            }
            .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(NomiPalette.warnSoft, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                .strokeBorder(NomiPalette.warn.opacity(0.24), lineWidth: 1)
        )
    }

    @ViewBuilder
    private var stageSection: some View {
        if isLoading {
            VStack(spacing: 10) {
                ProgressView()
                    .controlSize(.regular)
                Text(loadingMessage)
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            }
            .frame(maxWidth: .infinity, minHeight: 440)
        } else {
            switch deckMode {
            case .duel:
                duelStage
            case .triage:
                triageStage
            case .golden10:
                golden10Stage
            }
        }
    }

    private var loadingMessage: String {
        switch deckMode {
        case .duel:
            return "Loading comparisons…"
        case .triage:
            return "Loading reference library…"
        case .golden10:
            return "Loading Golden 10…"
        }
    }

    @ViewBuilder
    private var golden10Stage: some View {
        if kothLineup.count < 2 {
            NomiEmptyState(
                icon: "trophy",
                title: "No Golden 10 yet",
                message: "Run the automated tournament first to crown 10 finalists for expert review.",
                actionTitle: "Reload deck",
                action: {
                    Task { await loadDeck() }
                }
            )
            .frame(maxWidth: 560)
            .frame(maxWidth: .infinity, minHeight: 380)
        } else if let king = kothKing, let challenger = kothCurrentChallenger {
            let kingBadge = kothKingStreak > 0
                ? "King · \(kothKingStreak) win\(kothKingStreak == 1 ? "" : "s")"
                : "Seed #1"
            let challengerBadge = "Challenger \(kothChallengerIndex + 1) of \(kothLineup.count)"

            VStack(spacing: 14) {
                Text("Winner stays on — pick the stronger design to hold the throne.")
                    .font(.system(size: 15, weight: .medium))
                    .foregroundStyle(NomiPalette.text)
                    .multilineTextAlignment(.center)
                    .lineLimit(2)
                    .frame(maxWidth: 780)
                    .padding(.bottom, 2)

                HStack(alignment: .top, spacing: 18) {
                    duelOptionCard(
                        card: king,
                        optionLabel: kingBadge,
                        side: .left,
                        pillToneOverride: .accent,
                        pillIcon: kothKingStreak > 0 ? "crown" : nil
                    ) {
                        commitKothVote(direction: .left)
                    }
                    .id("koth-king-\(king.id)")
                    .transition(.opacity.combined(with: .scale(scale: 0.97)))

                    duelOptionCard(
                        card: challenger,
                        optionLabel: challengerBadge,
                        side: .right
                    ) {
                        commitKothVote(direction: .right)
                    }
                    .id("koth-challenger-\(challenger.id)-\(kothChallengerIndex)")
                    .transition(.asymmetric(
                        insertion: .opacity.combined(with: .move(edge: .trailing)),
                        removal: .opacity.combined(with: .scale(scale: 0.96))
                    ))
                }
            }
        } else if let champion = kothKing ?? kothLineup.first {
            goldenChampionView(champion)
        }
    }

    private func goldenChampionView(_ champion: DeckCard) -> some View {
        let championKey = champion.slug ?? champion.id
        let totalWins = kothWinsByCard[championKey] ?? kothKingStreak
        let totalMatches = kothHistory.count
        let subtitle = [champion.subtitle, champion.vertical]
            .compactMap { value -> String? in
                guard let trimmed = value?.trimmingCharacters(in: .whitespacesAndNewlines), !trimmed.isEmpty else {
                    return nil
                }
                return trimmed
            }
            .first

        return VStack(spacing: 16) {
            NomiPill(text: "Golden Champion Crowned", icon: "trophy", tone: .accent)

            NomiMediaFrame(
                client: client,
                imageURL: champion.imageURL,
                imageBase64: champion.imageBase64,
                title: champion.title,
                subtitle: champion.subtitle,
                groundHex: champion.groundHex,
                accentHex: champion.accentHex,
                mode: champion.mode,
                height: 360,
                aspectFill: false
            )

            VStack(spacing: 6) {
                Text(champion.title)
                    .font(.system(size: 19, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                    .multilineTextAlignment(.center)

                if let subtitle {
                    Text(subtitle)
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text2)
                }

                NomiPill(
                    text: "\(totalWins) win\(totalWins == 1 ? "" : "s") in \(totalMatches) match\(totalMatches == 1 ? "" : "es")",
                    tone: .neutral
                )
                .padding(.top, 4)
            }

            HStack(spacing: 10) {
                if let onOpenRankings {
                    Button("See rankings") {
                        onOpenRankings()
                    }
                    .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))
                    .focusEffectDisabled()
                }

                Button("Rematch") {
                    withAnimation(springAnimation) {
                        resetKothState(from: kothLineup)
                    }
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                .focusEffectDisabled()
            }
            .padding(.top, 2)
        }
        .frame(maxWidth: 720)
        .nomiCard(padding: 20, cornerRadius: NomiRadius.lg)
        .frame(maxWidth: .infinity)
        .transition(.opacity.combined(with: .scale(scale: 0.97)))
    }

    @ViewBuilder
    private var duelStage: some View {
        if let pair = currentPair {
            VStack(spacing: 14) {
                if let prompt = pair.prompt?.trimmingCharacters(in: .whitespacesAndNewlines), !prompt.isEmpty {
                    Text(prompt)
                        .font(.system(size: 15, weight: .medium))
                        .foregroundStyle(NomiPalette.text)
                        .multilineTextAlignment(.center)
                        .lineLimit(2)
                        .frame(maxWidth: 780)
                        .padding(.bottom, 2)
                }

                HStack(alignment: .top, spacing: 18) {
                    duelOptionCard(
                        card: pair.left,
                        optionLabel: "Option A",
                        side: .left
                    ) {
                        commitDuelVote(pair: pair, direction: .left)
                    }

                    duelOptionCard(
                        card: pair.right,
                        optionLabel: "Option B",
                        side: .right
                    ) {
                        commitDuelVote(pair: pair, direction: .right)
                    }
                }
            }
        } else {
            caughtUpEmptyState
        }
    }

    private func duelOptionCard(
        card: DeckCard,
        optionLabel: String,
        side: SwipeDirection,
        pillToneOverride: NomiPillTone? = nil,
        pillIcon: String? = nil,
        action: @escaping () -> Void
    ) -> some View {
        let isHovered = hoveredDuelSide == side
        let meta = card.vertical ?? card.generationId
        let pillTone = pillToneOverride ?? (isHovered ? .accent : .neutral)

        return Button(action: action) {
            VStack(alignment: .leading, spacing: 12) {
                NomiMediaFrame(
                    client: client,
                    imageURL: card.imageURL,
                    imageBase64: card.imageBase64,
                    title: card.title,
                    subtitle: card.subtitle,
                    groundHex: card.groundHex,
                    accentHex: card.accentHex,
                    mode: card.mode,
                    height: 420,
                    aspectFill: false
                )

                HStack(spacing: 8) {
                    NomiPill(text: optionLabel, icon: pillIcon, tone: pillTone)
                    Text(card.title)
                        .font(.system(size: 14, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                        .lineLimit(1)
                    Spacer(minLength: 8)
                    if let meta, !meta.isEmpty {
                        Text(meta)
                            .font(.system(size: 12))
                            .foregroundStyle(NomiPalette.text3)
                            .lineLimit(1)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .nomiCard(padding: 14, cornerRadius: NomiRadius.lg)
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.lg, style: .continuous)
                    .strokeBorder(
                        isHovered ? NomiPalette.accent.opacity(0.55) : .clear,
                        lineWidth: 1.5
                    )
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .disabled(isTransitioningCard)
        .onHover { hovering in
            withAnimation(.easeOut(duration: 0.14)) {
                hoveredDuelSide = hovering ? side : (hoveredDuelSide == side ? nil : hoveredDuelSide)
            }
        }
    }

    @ViewBuilder
    private var triageStage: some View {
        if let card = currentTriageCard {
            ZStack {
                VStack(alignment: .leading, spacing: 12) {
                    NomiMediaFrame(
                        client: client,
                        imageURL: card.imageURL,
                        imageBase64: card.imageBase64,
                        title: card.title,
                        subtitle: card.subtitle,
                        groundHex: card.groundHex,
                        accentHex: card.accentHex,
                        mode: card.mode,
                        height: 430,
                        aspectFill: false
                    )

                    HStack(spacing: 10) {
                        Text(card.title)
                            .font(.system(size: 15, weight: .semibold))
                            .foregroundStyle(NomiPalette.text)
                            .lineLimit(1)

                        if let vertical = card.vertical, !vertical.isEmpty {
                            Text(vertical)
                                .font(.system(size: 13))
                                .foregroundStyle(NomiPalette.text2)
                                .lineLimit(1)
                        }

                        Spacer(minLength: 8)

                        if let mode = card.mode, !mode.isEmpty {
                            NomiPill(text: mode.capitalized, tone: .neutral)
                        }

                        swatchDots(groundHex: card.groundHex, accentHex: card.accentHex)
                    }
                }
                .frame(maxWidth: 780)
                .nomiCard(padding: 14, cornerRadius: NomiRadius.lg)
                .overlay(alignment: dragStampAlignment) {
                    if let stamp = dragOverlayStamp {
                        NomiPill(
                            text: stamp.label,
                            icon: stamp.icon,
                            tone: stamp.tone
                        )
                        .padding(24)
                        .scaleEffect(1.06)
                        .transition(.opacity.combined(with: .scale(scale: 0.9)))
                        .allowsHitTesting(false)
                    }
                }
                .offset(x: dragOffset.width, y: dragOffset.height * 0.25)
                .rotationEffect(.degrees(Double(dragOffset.width) / 38.0))
                .gesture(triageDragGesture)
            }
            .frame(maxWidth: .infinity)
        } else {
            caughtUpEmptyState
        }
    }

    private func swatchDots(groundHex: String?, accentHex: String?) -> some View {
        HStack(spacing: 5) {
            if let groundHex, SoraFormatters.parseHexRGB(groundHex) != nil {
                Circle()
                    .fill(Color(soraHex: groundHex))
                    .frame(width: 12, height: 12)
                    .overlay(Circle().strokeBorder(NomiPalette.borderStrong, lineWidth: 1))
            }
            if let accentHex, SoraFormatters.parseHexRGB(accentHex) != nil {
                Circle()
                    .fill(Color(soraHex: accentHex))
                    .frame(width: 12, height: 12)
                    .overlay(Circle().strokeBorder(NomiPalette.borderStrong, lineWidth: 1))
            }
        }
    }

    private var dragOverlayStamp: (label: String, icon: String, tone: NomiPillTone)? {
        if dragOffset.width > dragRevealThreshold {
            return ("Keep", "checkmark", .accent)
        }
        if dragOffset.width < -dragRevealThreshold {
            return ("Pass", "xmark", .danger)
        }
        return nil
    }

    private var dragStampAlignment: Alignment {
        dragOffset.width >= 0 ? .topLeading : .topTrailing
    }

    private var triageDragGesture: some Gesture {
        DragGesture(minimumDistance: 8)
            .onChanged { value in
                guard !isTransitioningCard else { return }
                dragOffset = value.translation
            }
            .onEnded { value in
                guard !isTransitioningCard else { return }
                if value.translation.width > dragCommitThreshold {
                    performTriageTransition(.right)
                } else if value.translation.width < -dragCommitThreshold {
                    performTriageTransition(.left)
                } else {
                    withAnimation(springAnimation) {
                        dragOffset = .zero
                    }
                }
            }
    }

    private var actionDock: some View {
        HStack(spacing: 10) {
            switch deckMode {
            case .duel:
                Button {
                    triggerAction(.left)
                } label: {
                    dockButtonLabel(title: "Pick A", key: "←")
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

                Button {
                    recordTie()
                } label: {
                    dockButtonLabel(title: "Tie", key: "↓")
                }
                .buttonStyle(NomiButtonStyle(variant: .ghost, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

                Button {
                    triggerAction(.right)
                } label: {
                    dockButtonLabel(title: "Pick B", key: "→")
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

            case .triage:
                Button {
                    triggerAction(.left)
                } label: {
                    dockButtonLabel(title: "Pass", key: "←")
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

                Button {
                    triggerAction(.right)
                } label: {
                    dockButtonLabel(title: "Keep", key: "→")
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

                Button {
                    triggerAction(.up)
                } label: {
                    dockButtonLabel(title: "Top Pick", key: "↑")
                }
                .buttonStyle(NomiButtonStyle(variant: .subtleAccent, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

            case .golden10:
                Button {
                    triggerAction(.left)
                } label: {
                    dockButtonLabel(title: "Keep King", key: "←")
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)

                Button {
                    triggerAction(.right)
                } label: {
                    dockButtonLabel(title: "Crown Challenger", key: "→")
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                .focusEffectDisabled()
                .disabled(isTransitioningCard)
            }
        }
        .padding(.top, 2)
    }

    private func dockButtonLabel(title: String, key: String) -> some View {
        HStack(spacing: 8) {
            Text(title)
            Text(key)
                .font(.system(size: 11, weight: .medium))
                .opacity(0.68)
                .monospacedDigit()
        }
    }

    private var reasonsDisclosureRow: some View {
        VStack(spacing: 8) {
            Button {
                withAnimation(.easeOut(duration: 0.18)) {
                    showReasons.toggle()
                }
            } label: {
                HStack(spacing: 5) {
                    Text("Reason (optional)")
                        .font(.system(size: 12, weight: .medium))
                        .foregroundStyle(NomiPalette.text3)
                    if !selectedReasons.isEmpty {
                        Text("(\(selectedReasons.count))")
                            .font(.system(size: 12, weight: .semibold))
                            .foregroundStyle(NomiPalette.accentText)
                            .monospacedDigit()
                    }
                    Image(systemName: showReasons ? "chevron.up" : "chevron.down")
                        .font(.system(size: 9, weight: .semibold))
                        .foregroundStyle(NomiPalette.text3)
                }
            }
            .buttonStyle(.plain)

            if showReasons {
                HStack(spacing: 6) {
                    ForEach(VoteReasonTag.allCases) { tag in
                        let isSelected = selectedReasons.contains(tag)
                        Button {
                            if isSelected {
                                selectedReasons.remove(tag)
                            } else {
                                selectedReasons.insert(tag)
                            }
                        } label: {
                            Text(tag.plainLabel)
                                .font(.system(size: 12, weight: .medium))
                                .padding(.horizontal, 10)
                                .padding(.vertical, 5)
                                .foregroundStyle(isSelected ? NomiPalette.accentText : NomiPalette.text2)
                                .background(
                                    isSelected ? NomiPalette.accentSoft : NomiPalette.surface2,
                                    in: Capsule()
                                )
                                .overlay(
                                    Capsule().strokeBorder(
                                        isSelected ? NomiPalette.accent.opacity(0.32) : NomiPalette.border,
                                        lineWidth: 1
                                    )
                                )
                        }
                        .buttonStyle(.plain)
                    }
                }
                .transition(.opacity.combined(with: .move(edge: .top)))
            }
        }
    }

    private var caughtUpEmptyState: some View {
        VStack(spacing: 12) {
            NomiEmptyState(
                icon: "checkmark.circle",
                title: "All caught up",
                message: deckMode == .duel
                    ? "You've reviewed every side-by-side comparison in this deck."
                    : "You've reviewed every reference site for this filter.",
                actionTitle: "Reload deck",
                action: {
                    Task { await loadDeck() }
                }
            )
            if let onOpenRankings {
                Button("See rankings") {
                    onOpenRankings()
                }
                .buttonStyle(NomiButtonStyle(variant: .ghost, size: .regular))
            }
        }
        .frame(maxWidth: 560)
        .frame(maxWidth: .infinity, minHeight: 380)
    }

    private var sortedVerticals: [String] {
        discoveredVerticals.sorted { $0.localizedCaseInsensitiveCompare($1) == .orderedAscending }
    }

    private var currentPair: DeckPair? {
        guard currentIndex >= 0, currentIndex < pairs.count else { return nil }
        return pairs[currentIndex]
    }

    private var currentTriageCard: DeckCard? {
        guard currentIndex >= 0, currentIndex < cards.count else { return nil }
        return cards[currentIndex]
    }

    private var kothCurrentChallenger: DeckCard? {
        guard kothChallengerIndex >= 1, kothChallengerIndex < kothLineup.count else { return nil }
        return kothLineup[kothChallengerIndex]
    }

    private var remainingCount: Int {
        switch deckMode {
        case .duel:
            return max(0, pairs.count - currentIndex)
        case .triage:
            return max(0, cards.count - currentIndex)
        case .golden10:
            guard kothLineup.count >= 2 else { return 0 }
            return max(0, kothLineup.count - kothChallengerIndex)
        }
    }

    private func handleKeyVote(_ direction: SwipeDirection) -> KeyPress.Result {
        guard remainingCount > 0, !isTransitioningCard else { return .ignored }
        triggerAction(direction)
        return .handled
    }

    private func handleKeyDown() -> KeyPress.Result {
        guard remainingCount > 0, !isTransitioningCard else { return .ignored }
        if deckMode == .duel {
            recordTie()
            return .handled
        }
        return .ignored
    }

    private func handleKeyUp() -> KeyPress.Result {
        guard remainingCount > 0, !isTransitioningCard, deckMode == .triage else { return .ignored }
        triggerAction(.up)
        return .handled
    }

    private func triggerAction(_ direction: SwipeDirection) {
        guard remainingCount > 0, !isTransitioningCard else { return }
        NSHapticFeedbackManager.defaultPerformer.perform(.alignment, performanceTime: .now)
        switch deckMode {
        case .duel:
            if let pair = currentPair {
                commitDuelVote(pair: pair, direction: direction)
            }
        case .triage:
            performTriageTransition(direction)
        case .golden10:
            if direction == .left || direction == .right {
                commitKothVote(direction: direction)
            }
        }
    }

    private func commitKothVote(direction: SwipeDirection) {
        guard !isTransitioningCard,
              direction == .left || direction == .right,
              let king = kothKing,
              let challenger = kothCurrentChallenger
        else { return }

        isTransitioningCard = true
        hoveredDuelSide = nil

        let matchNumber = kothChallengerIndex
        let kingKey = king.slug ?? king.id
        let challengerKey = challenger.slug ?? challenger.id
        let challengerWins = (direction == .right)
        let winnerKey = challengerWins ? challengerKey : kingKey
        let loserKey = challengerWins ? kingKey : challengerKey

        let payload = VotePayload(
            mode: "pairwise",
            targetId: "golden10:m\(matchNumber)",
            decision: challengerWins ? .preferRight : .preferLeft,
            winnerId: winnerKey,
            loserId: loserKey,
            subjectType: "reference",
            leftId: kingKey,
            rightId: challengerKey,
            scenarioId: "golden10:m\(matchNumber)",
            verdict: challengerWins ? "right" : "left",
            reasonTags: selectedReasons.map(\.rawValue),
            expertId: client.expertId,
            expertRole: client.expertRole
        )
        submitVoteAsync(payload)

        withAnimation(springAnimation) {
            if challengerWins {
                kothKing = challenger
                kothKingStreak = 1
            } else {
                kothKingStreak += 1
            }
            kothWinsByCard[winnerKey, default: 0] += 1
            kothHistory.append((king: kingKey, challenger: challengerKey, winner: winnerKey))
            kothChallengerIndex += 1
        }

        Task {
            try? await Task.sleep(for: .milliseconds(160))
            isTransitioningCard = false
        }
    }

    private func resetKothState(from lineup: [DeckCard]) {
        kothLineup = lineup
        kothKing = lineup.first
        kothChallengerIndex = 1
        kothKingStreak = 0
        kothWinsByCard = [:]
        kothHistory = []
    }

    private func performTriageTransition(_ direction: SwipeDirection) {
        guard let card = currentTriageCard, !isTransitioningCard else { return }
        isTransitioningCard = true

        let targetOffset: CGSize
        switch direction {
        case .left:
            targetOffset = CGSize(width: -640, height: 30)
        case .right:
            targetOffset = CGSize(width: 640, height: 30)
        case .up:
            targetOffset = CGSize(width: 0, height: -420)
        }

        withAnimation(springAnimation) {
            dragOffset = targetOffset
        }

        commitTriageVote(card: card, direction: direction)

        Task {
            try? await Task.sleep(for: .milliseconds(170))
            dragOffset = .zero
            currentIndex += 1
            isTransitioningCard = false
        }
    }

    private func recordTie() {
        guard let pair = currentPair, !isTransitioningCard else { return }
        isTransitioningCard = true
        let subject = resolveSubjectType(for: pair.left.id)
        let payload = VotePayload(
            mode: deckMode.rawValue,
            targetId: pair.id,
            decision: .tie,
            subjectType: subject,
            leftId: pair.left.id,
            rightId: pair.right.id,
            reasonTags: selectedReasons.map(\.rawValue),
            expertId: client.expertId,
            expertRole: client.expertRole
        )
        submitVoteAsync(payload)
        currentIndex += 1
        isTransitioningCard = false
    }

    private func commitDuelVote(pair: DeckPair, direction: SwipeDirection) {
        guard !isTransitioningCard else { return }
        isTransitioningCard = true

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
            mode: deckMode.rawValue,
            targetId: pair.id,
            decision: decision,
            winnerId: winnerId,
            loserId: loserId,
            subjectType: resolveSubjectType(for: pair.left.id),
            leftId: pair.left.id,
            rightId: pair.right.id,
            reasonTags: selectedReasons.map(\.rawValue),
            expertId: client.expertId,
            expertRole: client.expertRole
        )
        submitVoteAsync(payload)
        hoveredDuelSide = nil
        currentIndex += 1
        isTransitioningCard = false
    }

    private func commitTriageVote(card: DeckCard, direction: SwipeDirection) {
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
            mode: deckMode.rawValue,
            targetId: card.id,
            decision: decision,
            winnerId: direction == .left ? nil : card.id,
            loserId: direction == .left ? card.id : nil,
            subjectType: resolveSubjectType(for: card.id),
            reasonTags: selectedReasons.map(\.rawValue),
            expertId: client.expertId,
            expertRole: client.expertRole
        )
        submitVoteAsync(payload)
    }

    private func resolveSubjectType(for itemId: String) -> String {
        if deckMode == .triage || deckMode == .golden10 || itemId.hasPrefix("ref:") {
            return "reference"
        }
        return "sora_gen"
    }

    private func submitVoteAsync(_ payload: VotePayload) {
        selectedReasons.removeAll()

        if client.connectionState == .offlinePreview {
            showToast("Saved (sample)", tone: .accent)
            return
        }

        Task {
            do {
                _ = try await client.submitVote(payload)
                showToast("Saved", tone: .accent)
            } catch {
                showToast(client.friendlyErrorMessage(for: error), tone: .danger)
            }
        }
    }

    private func showToast(_ message: String, tone: NomiPillTone) {
        toastDismissTask?.cancel()
        withAnimation(.easeOut(duration: 0.16)) {
            feedbackToast = FeedbackToast(message: message, tone: tone)
        }
        toastDismissTask = Task {
            try? await Task.sleep(for: .milliseconds(1800))
            guard !Task.isCancelled else { return }
            withAnimation(.easeOut(duration: 0.22)) {
                feedbackToast = nil
            }
        }
    }

    private func loadDeck() async {
        isLoading = true
        loadError = nil
        currentIndex = 0
        dragOffset = .zero
        hoveredDuelSide = nil
        isTransitioningCard = false
        defer { isLoading = false }

        if client.connectionState == .offlinePreview {
            switch deckMode {
            case .duel:
                pairs = SampleFixtures.duelDeck.pairs
                cards = []
                resetKothState(from: [])
            case .triage:
                let sampleCards = SampleFixtures.triageDeck.cards
                recordVerticals(from: sampleCards)
                if selectedVertical == "all" {
                    cards = sampleCards
                } else {
                    cards = sampleCards.filter { $0.vertical == selectedVertical }
                }
                pairs = []
                resetKothState(from: [])
            case .golden10:
                pairs = []
                cards = SampleFixtures.golden10Deck.cards
                resetKothState(from: SampleFixtures.golden10Deck.cards)
            }
            return
        }

        do {
            let verticalParam = (deckMode == .triage && selectedVertical != "all") ? selectedVertical : nil
            let subjectParam: String?
            switch deckMode {
            case .duel:
                subjectParam = "all"
            case .triage:
                subjectParam = "reference"
            case .golden10:
                subjectParam = nil
            }
            let deck = try await client.fetchDeck(mode: deckMode, subject: subjectParam, vertical: verticalParam)
            pairs = deck.pairs
            cards = deck.cards
            if deckMode == .triage {
                recordVerticals(from: deck.cards)
            }
            if deckMode == .golden10 {
                resetKothState(from: deck.cards)
            } else {
                resetKothState(from: [])
            }
        } catch {
            pairs = []
            cards = []
            resetKothState(from: [])
            loadError = client.friendlyErrorMessage(for: error)
        }
    }

    private func recordVerticals(from deckCards: [DeckCard]) {
        for card in deckCards {
            if let vertical = card.vertical?.trimmingCharacters(in: .whitespacesAndNewlines), !vertical.isEmpty {
                discoveredVerticals.insert(vertical)
            }
        }
    }
}
