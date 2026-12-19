package ai.nomi.app.screens.more

import ai.nomi.data.AppStateStore
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.designsystem.navigation.NomiFeatures
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.add

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val SectionSpacing = 20.dp
private val BottomPad = 32.dp

@Composable
fun MoreScreen(
    appState: AppStateStore,
    driver: ChatCoreDriver,
    onOpenFeature: (id: String) -> Unit,
    onCustomizeDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val pins by appState.drawerPins.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    MoreContent(
        pins = pins,
        onTogglePin = { id ->
            val next = if (id in pins) pins - id else pins + id
            scope.launch {
                ai.nomi.data.Executor.run(context = "more: update pins", onError = { _, _ -> }) {
                    driver.execute(
                        CoreCommand.UpdatePreferences(
                            buildJsonObject {
                                put("drawer_pins", buildJsonArray { next.forEach(::add) })
                            },
                        ),
                    )
                }
            }
        },
        onOpenFeature = onOpenFeature,
        onCustomizeDrawer = onCustomizeDrawer,
        modifier = modifier,
    )
}

@Composable
fun MoreContent(
    pins: List<String>,
    onTogglePin: (id: String) -> Unit,
    onOpenFeature: (id: String) -> Unit,
    onCustomizeDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val phone = isPhoneLayout()
    val padH = if (phone) PhonePadH else DesktopPadH
    val safePad = if (phone) Modifier.statusBarsPadding() else Modifier.safeDrawingPadding()

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .then(safePad),
    ) {
        NvTopBar(
            title = "All Features",
            frosted = true,
        )

        Box(
            Modifier.weight(1f).fillMaxWidth(),
            contentAlignment = Alignment.TopCenter,
        ) {
            Column(
                Modifier
                    .widthIn(max = ContentMaxWidth)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(start = padH, end = padH, top = SectionSpacing, bottom = BottomPad),
                verticalArrangement = Arrangement.spacedBy(SectionSpacing),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        text = "Everything in Nomi in one place, opened from the drawer's More. Each place can be pinned to the drawer (or unpinned) right here; the drawer's order is set in Preferences.",
                        style = NvType.body,
                        color = Nv.text2,
                    )
                    NvButton(
                        label = "Customize drawer order",
                        onClick = onCustomizeDrawer,
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Sm,
                    )
                }

                NomiFeatures.Sections.forEach { section ->
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(
                            text = section.title,
                            style = NvType.title.copy(fontWeight = FontWeight.SemiBold),
                            color = Nv.text,
                            modifier = Modifier.semantics { heading() },
                        )

                        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            section.ids.forEach { id ->
                                val feat = NomiFeatures.All[id] ?: return@forEach
                                val pinned = id in pins || feat.isPermanent
                                val cardFill = if (pinned) Nv.accentSoft.copy(alpha = 0.28f) else Nv.surface
                                val cardBorder = if (pinned) Nv.accent.copy(alpha = 0.45f) else Nv.border
                                val iconBg = if (pinned) Nv.accentSoft else Nv.surface2
                                val iconTint = if (pinned) Nv.accentText else Nv.text2

                                Row(
                                    Modifier
                                        .fillMaxWidth()
                                        .nvCardSurface(
                                            shape = NvShapes.lg,
                                            fill = cardFill,
                                            borderColor = cardBorder,
                                            showSpecular = true,
                                        )
                                        .clickable(role = Role.Button) { onOpenFeature(id) }
                                        .padding(horizontal = 14.dp, vertical = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                                ) {
                                    Box(
                                        Modifier
                                            .size(38.dp)
                                            .clip(NvShapes.md)
                                            .background(iconBg),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        DsIcon(
                                            glyph = feat.glyph,
                                            size = 18.dp,
                                            tint = iconTint,
                                        )
                                    }

                                    Column(
                                        Modifier.weight(1f),
                                        verticalArrangement = Arrangement.spacedBy(2.dp),
                                    ) {
                                        Text(
                                            text = feat.label,
                                            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                            color = Nv.text,
                                        )
                                        Text(
                                            text = feat.description,
                                            style = NvType.meta,
                                            color = Nv.text3,
                                        )
                                    }

                                    if (feat.isPermanent) {
                                        Box(
                                            Modifier.size(40.dp),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            DsIcon(
                                                glyph = Lucide.Lock,
                                                size = 16.dp,
                                                tint = Nv.text3,
                                                contentDescription = "Always in drawer",
                                            )
                                        }
                                    } else if (id in NomiFeatures.PinnableIds) {
                                        val isPinned = id in pins
                                        Box(
                                            Modifier
                                                .size(40.dp)
                                                .clip(NvShapes.sm)
                                                .background(if (isPinned) Nv.accentSoft else Nv.surface2)
                                                .clickable(role = Role.Button) { onTogglePin(id) },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            DsIcon(
                                                glyph = Lucide.Pin,
                                                size = 16.dp,
                                                tint = if (isPinned) Nv.accentText else Nv.text3,
                                                contentDescription = if (isPinned) "Unpin ${feat.label} from drawer" else "Pin ${feat.label} to drawer",
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
