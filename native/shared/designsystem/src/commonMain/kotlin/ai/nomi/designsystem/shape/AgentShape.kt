package ai.nomi.designsystem.shape

import ai.nomi.designsystem.generated.NomiShapeSpecs
import ai.nomi.designsystem.generated.NomiMotionTokens
import ai.nomi.designsystem.generated.GradientSpec
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.theme.toFittedBrush
import ai.nomi.designsystem.theme.toTween
import androidx.compose.animation.core.animateOffsetAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.withFrameMillis
import androidx.compose.animation.core.snap
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp


private const val START_MS = 0L

/**
 * An agent's shape filled with its tone gradient. While [working] it runs the identity's motion
 * (not under reduced motion); [face] adds Nomi's eyes, which glance toward [lookAt]
 * (normalised −1..1 around the shape's centre, clamped).
 *
 * [live] (with [face]) brings it to life the way frontend-new's live Mascot does: it breathes, blinks, lets its eyes
 * wander, looks at [lookAt], and plays [mood] (by default thinking while [working], else idle) in place of the
 * identity's motion. Reduced motion holds the pose still.
 */
@Composable
fun AgentShape(
    identity: AgentIdentity,
    size: Dp,
    working: Boolean = false,
    face: Boolean = false,
    lookAt: Offset? = null,
    modifier: Modifier = Modifier,
    live: Boolean = false,
    mood: FaceMood? = null,
) {
    if (live && face) {
        LiveAgentShape(identity, size, mood ?: if (working) FaceMood.Thinking else FaceMood.Idle, lookAt, modifier)
        return
    }
    val animate = working && !NomiTheme.reducedMotion
    val elapsedMs = remember { mutableLongStateOf(START_MS) }
    if (animate) {
        LaunchedEffect(identity.motion) {
            val start = withFrameMillis { it }
            while (true) withFrameMillis { elapsedMs.longValue = it - start }
        }
    }
    val look by animateOffsetAsState(
        targetValue = clampLook(lookAt),
        animationSpec = if (NomiTheme.reducedMotion) snap() else NomiMotionTokens.spatialDefault.toTween(),
        label = "nomi-look",
    )
    // Elapsed time is read inside graphicsLayer, so each frame re-draws instead of recomposing.
    AgentShapeFrame(
        identity, size,
        frame = { if (animate) motionFrame(identity.motion, elapsedMs.longValue) else MotionFrame.Rest },
        face = face, look = look, modifier = modifier,
    )
}

/** The stateless drawing of an [AgentShape] at one [frame]; also what screenshot tests render at a fixed time. */
@Composable
internal fun AgentShapeFrame(
    identity: AgentIdentity,
    size: Dp,
    frame: () -> MotionFrame,
    face: Boolean,
    look: Offset,
    modifier: Modifier = Modifier,
) {
    val spec = NomiShapeSpecs.all[identity.shape] ?: NomiShapeSpecs.all.getValue(NomiIdentity.shape)
    val shape = remember(spec) { PolarShape(spec) }
    val gradient: GradientSpec = NomiTheme.gradients.all[identity.tone] ?: NomiTheme.gradients.all.getValue(NomiIdentity.tone)
    val brush = remember(gradient) { gradient.toFittedBrush() }
    val eyes = Color(gradient.onColor)
    val sizePx = with(LocalDensity.current) { size.toPx() }
    Box(
        modifier
            .size(size)
            .graphicsLayer {
                val frame = frame()
                rotationZ = frame.rotationDeg
                scaleX = frame.scaleX
                scaleY = frame.scaleY
                translationX = frame.translateXFraction * sizePx
                translationY = frame.translateYFraction * sizePx
            }
            .background(brush, shape)
            .drawWithContent {
                drawContent()
                if (face) drawNomiFace(eyes, look)
            },
    )
}

private const val MS_PER_SECOND = 1000.0
private const val LIFT_BOX = 100f

@Composable
private fun LiveAgentShape(identity: AgentIdentity, size: Dp, mood: FaceMood, lookAt: Offset?, modifier: Modifier) {
    val reduced = NomiTheme.reducedMotion
    val seed = remember(identity) { faceSeed(identity.shape + identity.tone) }
    val pose = remember { mutableStateOf(FacePose()) }
    val target by rememberUpdatedState(lookAt?.let { clampLook(it) }?.let { FaceGaze(it.x, it.y) })
    val shownMood by rememberUpdatedState(mood)
    if (reduced) {
        // Still: the pose of the mood at rest, looking straight at the target, with no frame loop.
        SideEffect { pose.value = facePose(seed, 0.0, mood, target, reducedMotion = true) }
    }
    if (!reduced) LaunchedEffect(seed) {
        var follow = FollowState.Rest
        var fromMood = shownMood
        var currentMood = shownMood
        var changedAt = START_MS
        var lastMs: Long? = null
        val start = withFrameMillis { it }
        while (true) {
            withFrameMillis { now ->
                val elapsed = now - start
                val dt = lastMs?.let { (now - it) / MS_PER_SECOND } ?: 0.0
                lastMs = now
                if (shownMood != currentMood) {
                    fromMood = currentMood
                    currentMood = shownMood
                    changedAt = elapsed
                }
                follow = followStep(follow, target, dt.toFloat(), reduced = false).first
                val time = elapsed / MS_PER_SECOND
                val gaze = followGaze(follow)
                val moodPose = facePose(seed, time, currentMood, gaze, reducedMotion = false)
                val progress = moodProgress(elapsed - changedAt)
                pose.value = if (progress < 1f) blendPoses(facePose(seed, time, fromMood, gaze, reducedMotion = false), moodPose, progress) else moodPose
            }
        }
    }
    val spec = NomiShapeSpecs.all[identity.shape] ?: NomiShapeSpecs.all.getValue(NomiIdentity.shape)
    val shape = remember(spec) { PolarShape(spec) }
    val gradient: GradientSpec = NomiTheme.gradients.all[identity.tone] ?: NomiTheme.gradients.all.getValue(NomiIdentity.tone)
    val brush = remember(gradient) { gradient.toFittedBrush() }
    val eyes = Color(gradient.onColor)
    val sizePx = with(LocalDensity.current) { size.toPx() }
    // The pose is read inside graphicsLayer and draw, so each frame re-draws instead of recomposing.
    Box(
        modifier
            .size(size)
            .graphicsLayer {
                val p = pose.value
                rotationZ = p.rollDeg
                scaleX = p.scaleX
                scaleY = p.scaleY
                translationY = p.lift / LIFT_BOX * sizePx
            }
            .background(brush, shape)
            .drawWithContent {
                drawContent()
                drawLiveFace(eyes, pose.value)
            },
    )
}
