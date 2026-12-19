package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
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
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

enum class NvButtonVariant { Primary, Secondary, Ghost, Danger }

enum class NvButtonSize { Sm, Md, Lg }

@Composable
fun NvButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    variant: NvButtonVariant = NvButtonVariant.Primary,
    size: NvButtonSize = NvButtonSize.Md,
    fullWidth: Boolean = false,
    enabled: Boolean = true,
    loading: Boolean = false,
    leadingIcon: NomiGlyph? = null,
    trailingIcon: NomiGlyph? = null,
) {
    val active = enabled && !loading
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    var focused by remember { mutableStateOf(false) }

    val baseHeight = when (size) {
        NvButtonSize.Sm -> 30.dp
        NvButtonSize.Md -> 34.dp
        NvButtonSize.Lg -> 44.dp
    }
    val minHeight = if (NomiTheme.coarsePointer || isPhoneLayout()) maxOf(baseHeight, NvTouchFloor) else baseHeight
    val padX = when (size) {
        NvButtonSize.Sm -> 10.dp
        NvButtonSize.Md -> 13.dp
        NvButtonSize.Lg -> 16.dp
    }
    val fontSize = when (size) {
        NvButtonSize.Sm -> 12.sp
        NvButtonSize.Md -> 13.sp
        NvButtonSize.Lg -> 14.sp
    }
    val iconSize = when (size) {
        NvButtonSize.Sm -> 13.dp
        NvButtonSize.Md -> 14.dp
        NvButtonSize.Lg -> 15.dp
    }

    val fill = when (variant) {
        NvButtonVariant.Primary -> if (active && hovered) Nv.accent.copy(alpha = 0.92f) else Nv.accent
        NvButtonVariant.Secondary -> if (active && (hovered || pressed)) Nv.surfaceHover else Nv.surface
        NvButtonVariant.Ghost -> if (active && (hovered || pressed)) Nv.surfaceHover else Color.Transparent
        NvButtonVariant.Danger -> if (active && (hovered || pressed)) Nv.danger.copy(alpha = 0.22f) else Nv.dangerSoft
    }
    val contentColor = when (variant) {
        NvButtonVariant.Primary -> Nv.accentInk
        NvButtonVariant.Secondary -> Nv.text
        NvButtonVariant.Ghost -> if (active && hovered) Nv.text else Nv.text2
        NvButtonVariant.Danger -> Nv.danger
    }
    val borderColor = when (variant) {
        NvButtonVariant.Secondary -> if (active && hovered) Nv.borderStrong else Nv.border
        NvButtonVariant.Danger -> Nv.danger.copy(alpha = 0.30f)
        else -> null
    }
    val weight = if (variant == NvButtonVariant.Ghost) FontWeight.Medium else FontWeight.SemiBold
    val scale by animateFloatAsState(
        targetValue = if (active && pressed) 0.97f else 1f,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
        label = "nv-btn-scale",
    )
    val specularColor = Nv.specular
    val sized = if (fullWidth) modifier.fillMaxWidth() else modifier

    Row(
        sized
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
            .alpha(if (!enabled && !loading) 0.42f else 1f)
            .heightIn(min = minHeight)
            .dsFocusRing(focused, NvShapes.sm, Nv.accent, 2.dp, offset = 2.dp)
            .clip(NvShapes.sm)
            .background(fill, NvShapes.sm)
            .then(
                if (variant == NvButtonVariant.Secondary) {
                    Modifier.nvSpecularInset(NvShapes.sm, specularColor, yInset = 1.dp)
                } else {
                    Modifier
                },
            )
            .then(if (borderColor != null) Modifier.border(1.dp, borderColor, NvShapes.sm) else Modifier)
            .onFocusChanged { focused = it.isFocused }
            .clickable(
                interactionSource = interaction,
                indication = null,
                enabled = active,
                role = Role.Button,
                onClick = onClick,
            )
            .semantics {
                if (loading) stateDescription = "Loading"
            }
            .padding(horizontal = padX),
        horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (loading) {
            DsSpinner(size = 14.dp, tint = contentColor)
        } else if (leadingIcon != null) {
            DsIcon(leadingIcon, iconSize, contentColor)
        }
        Text(
            text = label,
            style = TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = weight,
                fontSize = fontSize,
                lineHeight = (fontSize.value + 4f).sp,
                color = contentColor,
            ),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (!loading && trailingIcon != null) {
            DsIcon(trailingIcon, iconSize, contentColor)
        }
    }
}

enum class NvBadgeTone { Neutral, Accent, Warn, Danger, Violet, Info }

@Composable
fun NvBadge(
    label: String,
    modifier: Modifier = Modifier,
    tone: NvBadgeTone = NvBadgeTone.Neutral,
    dot: Boolean = false,
) {
    val (bgColor, inkColor) = when (tone) {
        NvBadgeTone.Neutral -> Nv.surface2 to Nv.text2
        NvBadgeTone.Accent -> Nv.accentSoft to Nv.accentText
        NvBadgeTone.Warn -> Nv.warnBadgeBg to Nv.warnBadgeInk
        NvBadgeTone.Danger -> Nv.dangerSoft to Nv.danger
        NvBadgeTone.Violet -> Nv.violetSoft to Nv.violet
        NvBadgeTone.Info -> Nv.infoSoft to Nv.info
    }
    Row(
        modifier
            .height(22.dp)
            .clip(NvShapes.pill)
            .background(bgColor, NvShapes.pill)
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (dot) {
            Box(Modifier.size(6.dp).background(inkColor, CircleShape))
        }
        Text(
            text = label,
            style = TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.SemiBold,
                fontSize = 12.sp,
                lineHeight = 14.sp,
                color = inkColor,
            ).tabular(),
            maxLines = 1,
            softWrap = false,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

enum class NvCardElevation { Flat, Panel, Floating }

@Composable
fun NvCard(
    modifier: Modifier = Modifier,
    elevation: NvCardElevation = NvCardElevation.Flat,
    shape: Shape = NvShapes.lg,
    contentPadding: PaddingValues = PaddingValues(16.dp),
    footer: (@Composable RowScope.() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val panelLayers = nvPanelShadows()
    val floatLayers = nvFloatShadows()
    val fill = if (elevation == NvCardElevation.Floating) Nv.elevated else Nv.surface
    val borderColor = when (elevation) {
        NvCardElevation.Flat -> Nv.border
        NvCardElevation.Panel -> Color(panelLayers.first().color)
        NvCardElevation.Floating -> Nv.borderStrong
    }
    val shadowModifier = when (elevation) {
        NvCardElevation.Flat -> Modifier
        NvCardElevation.Panel -> Modifier.nvLayeredShadow(shape, panelLayers)
        NvCardElevation.Floating -> Modifier.nvLayeredShadow(shape, floatLayers)
    }
    Column(
        modifier
            .then(shadowModifier)
            .nvCardSurface(shape = shape, fill = fill, borderColor = borderColor, showSpecular = true),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(contentPadding),
            content = content,
        )
        if (footer != null) {
            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
                content = footer,
            )
        }
    }
}

data class NvSegment(
    val id: String,
    val label: String,
    val icon: NomiGlyph? = null,
    val badge: Int = 0,
)

@Composable
fun NvSegmented(
    items: List<NvSegment>,
    selectedId: String,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val innerShape = RoundedCornerShape(7.dp)
    val itemHeight = if (NomiTheme.coarsePointer) NvTouchFloor else 28.dp
    val specularColor = Nv.specular

    Row(
        modifier
            .clip(NvShapes.md)
            .background(Nv.bg, NvShapes.md)
            .border(1.dp, Nv.border, NvShapes.md)
            .padding(3.dp)
            .selectableGroup(),
        horizontalArrangement = Arrangement.spacedBy(3.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        items.forEach { item ->
            val selected = item.id == selectedId
            val interaction = remember { MutableInteractionSource() }
            val hovered by interaction.collectIsHoveredAsState()
            var focused by remember { mutableStateOf(false) }
            val textColor = when {
                selected -> Nv.text
                hovered -> Nv.text
                else -> Nv.text3
            }

            Row(
                Modifier
                    .weight(1f)
                    .heightIn(min = itemHeight)
                    .dsFocusRing(focused, innerShape, Nv.accent, 2.dp, offset = 0.dp)
                    .clip(innerShape)
                    .then(
                        if (selected) {
                            Modifier
                                .background(Nv.surface, innerShape)
                                .nvSpecularInset(innerShape, specularColor, yInset = 1.dp)
                                .border(1.dp, Nv.borderStrong, innerShape)
                        } else {
                            Modifier
                        },
                    )
                    .onFocusChanged { focused = it.isFocused }
                    .selectable(
                        selected = selected,
                        interactionSource = interaction,
                        indication = null,
                        role = Role.RadioButton,
                        onClick = { onSelect(item.id) },
                    )
                    .padding(horizontal = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(5.dp, Alignment.CenterHorizontally),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (item.icon != null) {
                    DsIcon(item.icon, 14.dp, textColor)
                }
                Text(
                    text = item.label,
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                        fontSize = 12.sp,
                        lineHeight = 14.sp,
                        color = textColor,
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (item.badge > 0) {
                    Box(
                        Modifier
                            .clip(NvShapes.pill)
                            .background(if (selected) Nv.accentSoft else Nv.surface2, NvShapes.pill)
                            .padding(horizontal = 5.dp, vertical = 1.dp),
                    ) {
                        Text(
                            text = item.badge.toString(),
                            style = TextStyle(
                                fontFamily = NomiTheme.families.sans,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 11.sp,
                                lineHeight = 13.sp,
                                color = if (selected) Nv.accentText else Nv.text2,
                            ).tabular(),
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun NvInput(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    placeholder: String = "",
    helper: String? = null,
    error: String? = null,
    singleLine: Boolean = true,
    enabled: Boolean = true,
    isPassword: Boolean = false,
    leadingIcon: NomiGlyph? = null,
    trailing: (@Composable () -> Unit)? = null,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    testTag: String? = null,
) {
    val mobileOrCoarse = isPhoneLayout() || NomiTheme.coarsePointer
    val minHeight = if (mobileOrCoarse) NvTouchFloor else 36.dp
    val fontSize = if (mobileOrCoarse) 16.sp else 13.5.sp
    var focused by remember { mutableStateOf(false) }

    val borderColor = when {
        error != null -> Nv.danger
        focused -> Nv.accent
        else -> Nv.inputBorder
    }
    val resolvedKeyboard = if (isPassword && keyboardOptions == KeyboardOptions.Default) {
        KeyboardOptions(keyboardType = KeyboardType.Password)
    } else {
        keyboardOptions
    }
    val fieldStyle = TextStyle(
        fontFamily = NomiTheme.families.sans,
        fontWeight = FontWeight.Normal,
        fontSize = fontSize,
        lineHeight = (fontSize.value + 5f).sp,
        color = Nv.text,
    )

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (label != null) {
            Text(
                text = label,
                style = TextStyle(
                    fontFamily = NomiTheme.families.sans,
                    fontWeight = FontWeight.Medium,
                    fontSize = 12.sp,
                    lineHeight = 16.sp,
                    color = Nv.text2,
                ),
            )
        }
        val tagMod = if (testTag != null) Modifier.testTag(testTag) else Modifier
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            modifier = tagMod
                .fillMaxWidth()
                .alpha(if (enabled) 1f else 0.45f)
                .onFocusChanged { focused = it.isFocused }
                .semantics {
                    if (error != null) this.error(error)
                },
            enabled = enabled,
            singleLine = singleLine,
            textStyle = fieldStyle,
            cursorBrush = SolidColor(Nv.accent),
            visualTransformation = if (isPassword) PasswordVisualTransformation() else VisualTransformation.None,
            keyboardOptions = resolvedKeyboard,
            keyboardActions = keyboardActions,
            decorationBox = { innerTextField ->
                Row(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = minHeight)
                        .dsFocusRing(focused && error == null, NvShapes.sm, Nv.accentSoft, 3.dp, offset = 0.dp)
                        .clip(NvShapes.sm)
                        .background(Nv.bg, NvShapes.sm)
                        .border(1.dp, borderColor, NvShapes.sm)
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (leadingIcon != null) {
                        DsIcon(leadingIcon, 16.dp, Nv.text3)
                    }
                    Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                        if (value.isEmpty() && placeholder.isNotEmpty()) {
                            Text(
                                text = placeholder,
                                style = fieldStyle.copy(color = Nv.text3),
                                maxLines = if (singleLine) 1 else Int.MAX_VALUE,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        innerTextField()
                    }
                    trailing?.invoke()
                }
            },
        )
        if (helper != null) {
            Text(
                text = helper,
                style = NvType.meta.copy(color = Nv.text3),
            )
        }
        if (error != null) {
            Text(
                text = error,
                style = NvType.meta.copy(color = Nv.danger),
            )
        }
    }
}

@Composable
fun NvTextarea(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    placeholder: String = "",
    helper: String? = null,
    error: String? = null,
    minLines: Int = 3,
    maxLines: Int = 6,
    enabled: Boolean = true,
    testTag: String? = null,
) {
    val mobileOrCoarse = isPhoneLayout() || NomiTheme.coarsePointer
    val fontSize = if (mobileOrCoarse) 16.sp else 14.sp
    val lineHeightSp = if (mobileOrCoarse) 22f else 21f
    val minHeight = (lineHeightSp * minLines + 20f).dp
    var focused by remember { mutableStateOf(false) }

    val borderColor = when {
        error != null -> Nv.danger
        focused -> Nv.accent
        else -> Nv.inputBorder
    }
    val fieldStyle = TextStyle(
        fontFamily = NomiTheme.families.sans,
        fontWeight = FontWeight.Normal,
        fontSize = fontSize,
        lineHeight = lineHeightSp.sp,
        color = Nv.text,
    )

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (label != null) {
            Text(
                text = label,
                style = TextStyle(
                    fontFamily = NomiTheme.families.sans,
                    fontWeight = FontWeight.Medium,
                    fontSize = 12.sp,
                    lineHeight = 16.sp,
                    color = Nv.text2,
                ),
            )
        }
        val tagMod = if (testTag != null) Modifier.testTag(testTag) else Modifier
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            modifier = tagMod
                .fillMaxWidth()
                .alpha(if (enabled) 1f else 0.45f)
                .onFocusChanged { focused = it.isFocused }
                .semantics {
                    if (error != null) this.error(error)
                },
            enabled = enabled,
            singleLine = false,
            minLines = minLines,
            maxLines = maxLines,
            textStyle = fieldStyle,
            cursorBrush = SolidColor(Nv.accent),
            decorationBox = { innerTextField ->
                Box(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = minHeight)
                        .dsFocusRing(focused && error == null, NvShapes.sm, Nv.accentSoft, 3.dp, offset = 0.dp)
                        .clip(NvShapes.sm)
                        .background(Nv.bg, NvShapes.sm)
                        .border(1.dp, borderColor, NvShapes.sm)
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                    contentAlignment = Alignment.TopStart,
                ) {
                    if (value.isEmpty() && placeholder.isNotEmpty()) {
                        Text(
                            text = placeholder,
                            style = fieldStyle.copy(color = Nv.text3),
                        )
                    }
                    innerTextField()
                }
            },
        )
        if (helper != null) {
            Text(text = helper, style = NvType.meta.copy(color = Nv.text3))
        }
        if (error != null) {
            Text(text = error, style = NvType.meta.copy(color = Nv.danger))
        }
    }
}

@Composable
fun NvSwitch(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    contentDescription: String? = null,
) {
    var focused by remember { mutableStateOf(false) }
    val trackColor by animateColorAsState(
        targetValue = if (checked) Nv.accent else Nv.surface2,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
        label = "nv-switch-track",
    )
    val trackBorder by animateColorAsState(
        targetValue = if (checked) Nv.accent else Nv.borderStrong,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
        label = "nv-switch-border",
    )
    val thumbColor by animateColorAsState(
        targetValue = if (checked) Nv.accentInk else Nv.text,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
        label = "nv-switch-thumb",
    )
    val thumbOffset by animateDpAsState(
        targetValue = if (checked) 19.dp else 3.dp,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut),
        label = "nv-switch-offset",
    )

    Box(
        modifier
            .widthIn(min = NvTouchFloor)
            .heightIn(min = NvTouchFloor)
            .alpha(if (enabled) 1f else 0.42f)
            .onFocusChanged { focused = it.isFocused }
            .toggleable(
                value = checked,
                enabled = enabled,
                role = Role.Switch,
                onValueChange = onCheckedChange,
            )
            .semantics {
                if (contentDescription != null) this.contentDescription = contentDescription
            },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier
                .size(width = 38.dp, height = 22.dp)
                .dsFocusRing(focused, NvShapes.pill, Nv.accent, 2.dp, offset = 2.dp)
                .clip(NvShapes.pill)
                .background(trackColor, NvShapes.pill)
                .border(1.dp, trackBorder, NvShapes.pill),
            contentAlignment = Alignment.CenterStart,
        ) {
            Box(
                Modifier
                    .offset(x = thumbOffset)
                    .size(16.dp)
                    .background(thumbColor, CircleShape),
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NvChoiceChips(
    items: List<NvSegment>,
    selectedId: String,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val minHeight = if (NomiTheme.coarsePointer || isPhoneLayout()) NvTouchFloor else 40.dp
    FlowRow(
        modifier.selectableGroup(),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items.forEach { item ->
            val selected = item.id == selectedId
            val interaction = remember { MutableInteractionSource() }
            val pressed by interaction.collectIsPressedAsState()
            val hovered by interaction.collectIsHoveredAsState()
            var focused by remember { mutableStateOf(false) }
            val scale by animateFloatAsState(
                targetValue = if (pressed) 0.96f else 1f,
                animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
                label = "nv-chip-scale",
            )
            val fill = if (selected) Nv.accentSoft else Nv.surface
            val borderColor = when {
                selected -> Nv.accent
                hovered -> Nv.text3
                else -> Nv.borderStrong
            }
            val textColor = if (selected) Nv.accentText else Nv.text

            Row(
                Modifier
                    .graphicsLayer {
                        scaleX = scale
                        scaleY = scale
                    }
                    .heightIn(min = minHeight)
                    .dsFocusRing(focused, NvShapes.pill, Nv.accent, 2.dp, offset = 2.dp)
                    .clip(NvShapes.pill)
                    .background(fill, NvShapes.pill)
                    .border(1.dp, borderColor, NvShapes.pill)
                    .onFocusChanged { focused = it.isFocused }
                    .selectable(
                        selected = selected,
                        interactionSource = interaction,
                        indication = null,
                        role = Role.RadioButton,
                        onClick = { onSelect(item.id) },
                    )
                    .padding(start = if (selected || item.icon != null) 12.dp else 16.dp, end = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (selected) {
                    DsIcon(Lucide.Check, 14.dp, textColor)
                } else if (item.icon != null) {
                    DsIcon(item.icon, 14.dp, Nv.text2)
                }
                Text(
                    text = item.label,
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.Medium,
                        fontSize = 14.sp,
                        lineHeight = 18.sp,
                        color = textColor,
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (item.badge > 0) {
                    Text(
                        text = item.badge.toString(),
                        style = TextStyle(
                            fontFamily = NomiTheme.families.sans,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 12.sp,
                            lineHeight = 14.sp,
                            color = if (selected) Nv.accentText else Nv.text3,
                        ).tabular(),
                    )
                }
            }
        }
    }
}

@Composable
fun NvSkeleton(
    modifier: Modifier = Modifier,
    height: Dp = 14.dp,
    shape: Shape = NvShapes.sm,
) {
    val base = Nv.surface
    val peak = Nv.surface2
    if (NomiTheme.reducedMotion) {
        Box(
            modifier
                .fillMaxWidth()
                .height(height)
                .clip(shape)
                .background(peak, shape),
        )
        return
    }
    val transition = rememberInfiniteTransition(label = "nv-skeleton")
    val shift by transition.animateFloat(
        initialValue = -1f,
        targetValue = 2f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 1800, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "nv-skeleton-shift",
    )
    Box(
        modifier
            .fillMaxWidth()
            .height(height)
            .clip(shape)
            .background(base, shape)
            .drawBehind {
                val startX = size.width * shift - size.width * 0.6f
                val endX = startX + size.width * 1.2f
                drawRect(
                    brush = Brush.horizontalGradient(
                        colors = listOf(base, peak, base),
                        startX = startX,
                        endX = endX,
                    ),
                )
            },
    )
}

@Composable
fun NvModalSurface(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    title: String? = null,
    subtitle: String? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val phone = isPhoneLayout()
    val panelShape = if (phone) NvShapes.sheet else NvShapes.xl
    val floatLayers = nvFloatShadows()
    val scrimInteraction = remember { MutableInteractionSource() }
    val panelInteraction = remember { MutableInteractionSource() }
    val closeSize = if (phone || NomiTheme.coarsePointer) NvTouchFloor else 32.dp

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = 0.48f))
                .clickable(
                    interactionSource = scrimInteraction,
                    indication = null,
                    onClick = onDismiss,
                ),
            contentAlignment = if (phone) Alignment.BottomCenter else Alignment.Center,
        ) {
            Column(
                modifier
                    .then(if (phone) Modifier.fillMaxWidth() else Modifier.padding(20.dp).widthIn(max = 480.dp).fillMaxWidth())
                    .nvLayeredShadow(panelShape, floatLayers)
                    .clip(panelShape)
                    .background(Nv.elevated, panelShape)
                    .border(1.dp, Nv.borderStrong, panelShape)
                    .clickable(
                        interactionSource = panelInteraction,
                        indication = null,
                        onClick = {},
                    )
                    .then(if (phone) Modifier.navigationBarsPadding() else Modifier),
            ) {
                if (phone) {
                    Box(
                        Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 2.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(
                            Modifier
                                .width(36.dp)
                                .height(4.dp)
                                .background(Nv.borderStrong, NvShapes.pill),
                        )
                    }
                }
                if (title != null || subtitle != null) {
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .padding(
                                start = if (phone) 16.dp else 20.dp,
                                end = if (phone) 8.dp else 12.dp,
                                top = if (phone) 8.dp else 14.dp,
                                bottom = 14.dp,
                            ),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(
                            Modifier.weight(1f),
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            if (title != null) {
                                Text(
                                    text = title,
                                    style = NvType.title.copy(color = Nv.text),
                                    modifier = Modifier.semantics { heading() },
                                )
                            }
                            if (subtitle != null) {
                                Text(
                                    text = subtitle,
                                    style = NvType.meta.copy(color = Nv.text3),
                                )
                            }
                        }
                        Box(
                            Modifier
                                .size(closeSize)
                                .clip(NvShapes.sm)
                                .clickable(role = Role.Button, onClick = onDismiss)
                                .semantics { contentDescription = "Close dialog" },
                            contentAlignment = Alignment.Center,
                        ) {
                            DsIcon(Lucide.X, 16.dp, Nv.text3)
                        }
                    }
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                }
                Column(
                    Modifier
                        .fillMaxWidth()
                        .verticalScroll(rememberScrollState())
                        .padding(
                            horizontal = if (phone) 16.dp else 20.dp,
                            vertical = if (phone) 16.dp else 18.dp,
                        ),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                    content = content,
                )
            }
        }
    }
}
