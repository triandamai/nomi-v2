package ai.nomi.designsystem.v4

import ai.nomi.designsystem.brand.NomiWordmark
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.FaceMood
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

typealias AgentMood = FaceMood

private val AuthCrewStripMembers = listOf(
    Crew.Koda,
    Crew.Dana,
    Crew.Kala,
    Crew.Sora,
    Crew.Rena,
)

private val CrewStripBreakpoint = 640.dp
private const val GOOGLE_MARK_GRID = 48f

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NvAuthShell(
    modifier: Modifier = Modifier,
    showCrewStrip: Boolean = true,
    headerTrailing: (@Composable () -> Unit)? = null,
    footer: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    BoxWithConstraints(modifier.fillMaxSize().background(Nv.bg)) {
        val wide = maxWidth >= CrewStripBreakpoint
        NvAuraBackdrop(Modifier.matchParentSize())
        Column(
            Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding(),
        ) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = 56.dp)
                    .padding(horizontal = if (wide) 24.dp else 16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                NomiWordmark(markSize = 24.dp, wordSize = 20f, color = Nv.text)
                headerTrailing?.invoke()
            }

            Box(
                Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(
                        start = 20.dp,
                        end = 20.dp,
                        top = if (wide) 16.dp else 20.dp,
                        bottom = 24.dp,
                    ),
                contentAlignment = if (wide) Alignment.Center else Alignment.TopCenter,
            ) {
                Column(
                    Modifier.widthIn(max = 380.dp).fillMaxWidth(),
                    content = content,
                )
            }

            val showStrip = showCrewStrip && wide
            if (showStrip || footer != null) {
                Column(
                    Modifier
                        .fillMaxWidth()
                        .padding(start = 20.dp, end = 20.dp, top = 12.dp, bottom = 24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    if (showStrip) {
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            AuthCrewStripMembers.forEach { member ->
                                Row(
                                    Modifier
                                        .clip(NvShapes.pill)
                                        .background(Nv.surface.copy(alpha = 0.8f), NvShapes.pill)
                                        .border(1.dp, Nv.border, NvShapes.pill)
                                        .padding(start = 7.dp, end = 10.dp, top = 5.dp, bottom = 5.dp),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Mascot(agent = member, size = 16.dp)
                                    Text(
                                        text = member.displayName,
                                        style = TextStyle(
                                            fontFamily = NomiTheme.families.sans,
                                            fontWeight = FontWeight.Medium,
                                            fontSize = 12.sp,
                                            lineHeight = 14.sp,
                                            color = Nv.text2,
                                        ),
                                        maxLines = 1,
                                    )
                                }
                            }
                        }
                    }
                    footer?.invoke()
                }
            }
        }
    }
}

@Composable
fun NvAuthStep(
    title: String,
    subtitle: String? = null,
    modifier: Modifier = Modifier,
    mood: AgentMood = AgentMood.Idle,
    error: String? = null,
    notice: String? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            AgentShape(
                identity = NomiIdentity,
                size = 32.dp,
                face = true,
                live = true,
                mood = mood,
            )
            Text(
                text = title,
                style = TextStyle(
                    fontFamily = NomiTheme.families.sans,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 19.sp,
                    lineHeight = 24.sp,
                    letterSpacing = (-0.38f).sp,
                    color = Nv.text,
                ),
                modifier = Modifier.padding(top = 4.dp).semantics { heading() },
            )
            if (subtitle != null) {
                Text(
                    text = subtitle,
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.Normal,
                        fontSize = 13.sp,
                        lineHeight = 19.5.sp,
                        color = Nv.text2,
                    ),
                )
            }
        }

        if (!notice.isNullOrBlank()) {
            Box(
                Modifier
                    .fillMaxWidth()
                    .clip(NvShapes.md)
                    .background(Nv.accentSoft, NvShapes.md)
                    .padding(horizontal = 11.dp, vertical = 9.dp)
                    .semantics { liveRegion = LiveRegionMode.Polite },
            ) {
                Text(
                    text = notice,
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.Normal,
                        fontSize = 12.5.sp,
                        lineHeight = 18.sp,
                        color = Nv.text,
                    ),
                )
            }
        }

        if (!error.isNullOrBlank()) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .clip(NvShapes.md)
                    .background(Nv.dangerSoft, NvShapes.md)
                    .border(1.dp, Nv.danger.copy(alpha = 0.28f), NvShapes.md)
                    .padding(horizontal = 12.dp, vertical = 10.dp)
                    .semantics { liveRegion = LiveRegionMode.Assertive },
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.Top,
            ) {
                DsIcon(Lucide.CircleAlert, 16.dp, Nv.danger, Modifier.padding(top = 1.dp))
                Text(
                    text = error,
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.Medium,
                        fontSize = 13.sp,
                        lineHeight = 18.sp,
                        color = Nv.text,
                    ),
                )
            }
        }

        content()
    }
}

@Composable
fun NvOtpInput(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    length: Int = 6,
    enabled: Boolean = true,
    isError: Boolean = false,
    fieldTag: String? = null,
    onComplete: (() -> Unit)? = null,
) {
    val digits = value.filter { it.isDigit() }.take(length)
    var focused by remember { mutableStateOf(false) }
    val activeIndex = minOf(digits.length, (length - 1).coerceAtLeast(0))
    val tagMod = if (fieldTag != null) Modifier.testTag(fieldTag) else Modifier

    BoxWithConstraints(modifier.fillMaxWidth().alpha(if (enabled) 1f else 0.5f)) {
        val gap = if (maxWidth < 300.dp) 4.dp else 6.dp
        BasicTextField(
            value = digits,
            onValueChange = { raw ->
                val cleaned = raw.filter { it.isDigit() }.take(length)
                if (cleaned != digits) {
                    onValueChange(cleaned)
                    if (cleaned.length == length && digits.length < length) {
                        onComplete?.invoke()
                    }
                }
            },
            modifier = tagMod
                .fillMaxWidth()
                .onFocusChanged { focused = it.isFocused }
                .semantics { contentDescription = "Verification code" },
            enabled = enabled,
            singleLine = true,
            textStyle = TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontSize = 20.sp,
                color = Color.Transparent,
            ),
            cursorBrush = SolidColor(Color.Transparent),
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.NumberPassword,
                imeAction = ImeAction.Done,
            ),
            decorationBox = { innerTextField ->
                Box(Modifier.fillMaxWidth()) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(gap),
                    ) {
                        for (index in 0 until length) {
                            val digit = digits.getOrNull(index)
                            val isActive = enabled && focused && index == activeIndex
                            val borderColor = when {
                                isError -> Nv.danger
                                isActive -> Nv.accent
                                digit != null -> Nv.text3
                                else -> Nv.inputBorder
                            }
                            Box(
                                Modifier
                                    .weight(1f)
                                    .height(52.dp)
                                    .dsFocusRing(isActive && !isError, NvShapes.md, Nv.accentSoft, 3.dp, offset = 0.dp)
                                    .clip(NvShapes.md)
                                    .background(Nv.bg, NvShapes.md)
                                    .border(1.dp, borderColor, NvShapes.md),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = digit?.toString() ?: "",
                                    style = TextStyle(
                                        fontFamily = NomiTheme.families.sans,
                                        fontWeight = FontWeight.SemiBold,
                                        fontSize = 20.sp,
                                        lineHeight = 24.sp,
                                        color = Nv.text,
                                    ).tabular(),
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                    Box(Modifier.matchParentSize().alpha(0f)) {
                        innerTextField()
                    }
                }
            },
        )
    }
}

private val GoogleMarkStrokes = listOf(
    Color(234, 67, 53) to "M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z",
    Color(66, 133, 244) to "M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z",
    Color(251, 188, 5) to "M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z",
    Color(52, 168, 83) to "M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z",
)

@Composable
private fun NvGoogleBadge(modifier: Modifier = Modifier) {
    val paths = remember {
        GoogleMarkStrokes.map { (color, d) -> color to PathParser().parsePathString(d).toPath() }
    }
    Canvas(modifier.size(18.dp)) {
        scale(
            scaleX = size.width / GOOGLE_MARK_GRID,
            scaleY = size.height / GOOGLE_MARK_GRID,
            pivot = Offset.Zero,
        ) {
            paths.forEach { (color, path) -> drawPath(path, color) }
        }
    }
}

@Composable
fun NvGoogleButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    busy: Boolean = false,
    enabled: Boolean = true,
) {
    val active = enabled && !busy
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    var focused by remember { mutableStateOf(false) }

    val fill = if (active && (hovered || pressed)) Nv.surfaceHover else Nv.surface
    val borderColor = if (active && hovered) Nv.borderStrong else Nv.border
    val specularColor = Nv.specular
    val scale by animateFloatAsState(
        targetValue = if (active && pressed) 0.97f else 1f,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
        label = "nv-google-scale",
    )
    val contentAlpha = when {
        busy -> 0.7f
        !enabled -> 0.42f
        else -> 1f
    }

    Row(
        modifier
            .fillMaxWidth()
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
            .alpha(contentAlpha)
            .height(NvTouchFloor)
            .dsFocusRing(focused, NvShapes.sm, Nv.accent, 2.dp, offset = 2.dp)
            .clip(NvShapes.sm)
            .background(fill, NvShapes.sm)
            .nvSpecularInset(NvShapes.sm, specularColor, yInset = 1.dp)
            .border(1.dp, borderColor, NvShapes.sm)
            .onFocusChanged { focused = it.isFocused }
            .clickable(
                interactionSource = interaction,
                indication = null,
                enabled = active,
                role = Role.Button,
                onClick = onClick,
            )
            .semantics {
                if (busy) stateDescription = "Opening Google"
            }
            .padding(horizontal = 16.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        val reducedMotion = NomiTheme.reducedMotion
        AnimatedContent(
            targetState = busy,
            transitionSpec = {
                if (reducedMotion) {
                    fadeIn(snap()) togetherWith fadeOut(snap())
                } else {
                    fadeIn(NvMotion.tween(NvMotion.fastMs)) togetherWith fadeOut(NvMotion.tween(NvMotion.fastMs))
                }
            },
            label = "nv-google-mark",
        ) { loading ->
            Box(Modifier.size(18.dp), contentAlignment = Alignment.Center) {
                if (loading) {
                    DsSpinner(size = 16.dp, tint = Nv.text2)
                } else {
                    NvGoogleBadge()
                }
            }
        }
        Text(
            text = label,
            style = TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.SemiBold,
                fontSize = 14.sp,
                lineHeight = 18.sp,
                color = Nv.text,
            ),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
