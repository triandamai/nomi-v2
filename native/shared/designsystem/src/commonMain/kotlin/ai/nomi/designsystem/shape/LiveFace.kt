package ai.nomi.designsystem.shape

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Size
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin

// The live face: frontend-new's Mascot brings the agent shape to life with open-bot-avatar 0.2.1 (blinks, idle eye
// wander, a look target, and the idle / thinking / happy moods). This is that engine's motion maths (motion.js,
// mood.js, follow.js), ported as is, and its eye marks drawn flat on the shape. The engine's 3D volume and body turn
// are left out, so the eyes take the whole look instead of sharing it with the turn.

/** What the face is doing: resting, working on something, or pleased. */
enum class FaceMood { Idle, Thinking, Happy }

/** A look target, −1..1 on both axes (x right, y down), with how much it wins over idle motion. */
data class FaceGaze(val x: Float, val y: Float, val weight: Float = 1f)

/**
 * One frame of the face. Lift is in the engine's 100-box units (negative is up), roll in degrees, the gaze and the
 * squints are −1..1 / 0..1, blink is closure 0..1, and [happy] swaps the pill eyes for arcs.
 */
data class FacePose(
    val lift: Float = 0f,
    val scaleX: Float = 1f,
    val scaleY: Float = 1f,
    val rollDeg: Float = 0f,
    val gazeX: Float = 0f,
    val gazeY: Float = 0f,
    val blink: Float = 0f,
    val squintL: Float = 0f,
    val squintR: Float = 0f,
    val happy: Boolean = false,
)

private const val FNV_OFFSET = 2166136261L
private const val FNV_PRIME = 16777619
private const val GOLDEN = 0x9e3779b1L
private const val MIX_A = 0x85ebca6bL
private const val MIX_B = 0xc2b2ae35L
private const val SHIFT_16 = 16
private const val SHIFT_13 = 13
private const val UINT_RANGE = 4294967296.0

/** The engine's per-avatar seed: FNV-1a of [key]. */
fun faceSeed(key: String): Int {
    var h = FNV_OFFSET.toInt()
    for (c in key) {
        h = h xor c.code
        h *= FNV_PRIME
    }
    return h
}

/** Stateless hash noise in [0, 1). */
fun faceNoise(seed: Int, n: Int): Float = noiseOf(seed, n).toFloat()

private fun noiseOf(seed: Int, n: Int): Double {
    var h = seed xor (n * GOLDEN.toInt())
    h = (h xor (h ushr SHIFT_16)) * MIX_A.toInt()
    h = (h xor (h ushr SHIFT_13)) * MIX_B.toInt()
    h = h xor (h ushr SHIFT_16)
    return h.toUInt().toDouble() / UINT_RANGE
}

private fun clampD(v: Double, lo: Double, hi: Double) = min(hi, max(lo, v))
private fun smooth(u: Double): Double = clampD(u, 0.0, 1.0).let { it * it * (3 - 2 * it) }

private const val BLINK_SLOT = 4.2
private const val BLINK_DURATION = 0.19
private const val BLINK_EARLIEST = 0.5
private const val BLINK_SPREAD = 2.9
private const val DOUBLE_BLINK_CHANCE = 0.8
private const val DOUBLE_BLINK_GAP = 0.34

/** Blink closure 0..1: one blink per ~4.2 s slot at a seeded offset, sometimes a double blink. */
fun blinkAt(seed: Int, t: Double): Float {
    val slot = floor(t / BLINK_SLOT).toInt()
    var closure = 0.0
    for (s in listOf(slot - 1, slot)) {
        val start = s * BLINK_SLOT + BLINK_EARLIEST + noiseOf(seed, s * 2) * BLINK_SPREAD
        val starts = if (noiseOf(seed, s * 2 + 1) > DOUBLE_BLINK_CHANCE) listOf(start, start + DOUBLE_BLINK_GAP) else listOf(start)
        for (b in starts) {
            val u = (t - b) / BLINK_DURATION
            if (u > 0 && u < 1) closure = max(closure, sin(PI * u))
        }
    }
    return closure.toFloat()
}

private const val WANDER_SLOT = 1.9
private const val WANDER_CENTRED = 0.4
private const val WANDER_X = 0.6
private const val WANDER_Y = 0.35
private const val WANDER_SACCADE = 0.16
private const val WANDER_KEY = 1000

/** Idle eye wander: short holds between quick saccades, centred more often than not. */
fun wanderAt(seed: Int, t: Double): Offset {
    val s = floor(t / WANDER_SLOT).toInt()
    fun target(k: Int): Pair<Double, Double> =
        if (noiseOf(seed, WANDER_KEY + k * 3) < WANDER_CENTRED) 0.0 to 0.0
        else (noiseOf(seed, WANDER_KEY + 1 + k * 3) * 2 - 1) * WANDER_X to (noiseOf(seed, WANDER_KEY + 2 + k * 3) * 2 - 1) * WANDER_Y
    val a = target(s - 1)
    val b = target(s)
    val e = smooth((t - s * WANDER_SLOT) / WANDER_SACCADE)
    return Offset((a.first + (b.first - a.first) * e).toFloat(), (a.second + (b.second - a.second) * e).toFloat())
}

private const val PHASE_KEY = 7
private const val PHASE_SPAN = 10
private const val HAPPY_PERIOD = 0.92
private const val HAPPY_LIFT = -3.2
private const val HAPPY_LAND = 0.12
private const val HAPPY_SQUASH = 0.09
private const val HAPPY_STRETCH = 0.03
private const val HAPPY_WIDEN = 0.07
private const val HAPPY_NARROW = 0.015
private const val HAPPY_ROLL = 4.5
private const val THINK_ROLL = -5.0
private const val THINK_ROLL_SWAY = 1.4
private const val THINK_ROLL_PERIOD = 4.1
private const val THINK_LIFT = -0.5
private const val THINK_LIFT_PERIOD = 5.2
private const val THINK_GAZE_X = 0.55
private const val THINK_GAZE_SWAY = 0.3
private const val THINK_GAZE_PERIOD = 5.6
private const val THINK_GAZE_Y = -0.8
private const val THINK_SQUINT_L = 0.22
private const val THINK_SQUINT_R = 0.32
private const val THINK_SQUINT_SWAY = 0.1
private const val THINK_SQUINT_PERIOD = 3.1
private const val THINK_BLINK_RATE = 0.7
private const val IDLE_ROLL = 1.6
private const val IDLE_ROLL_PERIOD = 5.3
private const val IDLE_ROLL_PHASE = 2.0
private const val IDLE_LIFT = -0.45
private const val BREATH_PERIOD = 3.4
private const val BREATH_Y = 0.012
private const val BREATH_X = 0.008
private const val TAU = 2 * PI

/** The engine's pose for [mood] at [timeSec], with [gaze] winning over idle wander by its weight. */
fun facePose(seed: Int, timeSec: Double, mood: FaceMood, gaze: FaceGaze?, reducedMotion: Boolean): FacePose {
    // Per-avatar phase offset so several faces on a screen don't move in lockstep.
    val t = if (reducedMotion) 0.0 else timeSec + noiseOf(seed, PHASE_KEY) * PHASE_SPAN
    fun wave(period: Double, phase: Double = 0.0) = if (reducedMotion) 0.0 else sin(TAU * t / period + phase)
    var lift = 0.0
    var sx = 1.0
    var sy = 1.0
    var roll = 0.0
    var gazeX = 0.0
    var gazeY = 0.0
    var blink = 0.0
    var squintL = 0.0
    var squintR = 0.0
    var happy = false
    when (mood) {
        FaceMood.Happy -> {
            val p = if (reducedMotion) 0.5 else ((t % HAPPY_PERIOD) + HAPPY_PERIOD) % HAPPY_PERIOD / HAPPY_PERIOD
            val air = 4 * p * (1 - p)
            val moving = if (reducedMotion) 0.0 else 1.0
            val land = if (reducedMotion) 0.0 else clampD(1 - min(p, 1 - p) / HAPPY_LAND, 0.0, 1.0)
            lift = HAPPY_LIFT * air * moving
            sy = 1 - HAPPY_SQUASH * land + HAPPY_STRETCH * air * moving
            sx = 1 + HAPPY_WIDEN * land - HAPPY_NARROW * air * moving
            roll = HAPPY_ROLL * wave(HAPPY_PERIOD * 2)
            happy = true
        }
        FaceMood.Thinking -> {
            roll = THINK_ROLL + THINK_ROLL_SWAY * wave(THINK_ROLL_PERIOD)
            lift = THINK_LIFT * (1 - cos(TAU * t / THINK_LIFT_PERIOD)) * (if (reducedMotion) 0.0 else 1.0)
            gazeX = THINK_GAZE_X + THINK_GAZE_SWAY * wave(THINK_GAZE_PERIOD)
            gazeY = THINK_GAZE_Y
            squintL = THINK_SQUINT_L
            squintR = THINK_SQUINT_R + THINK_SQUINT_SWAY * wave(THINK_SQUINT_PERIOD)
            if (!reducedMotion) blink = blinkAt(seed, t * THINK_BLINK_RATE).toDouble()
        }
        FaceMood.Idle -> {
            roll = IDLE_ROLL * wave(IDLE_ROLL_PERIOD, IDLE_ROLL_PHASE)
            lift = if (reducedMotion) 0.0 else IDLE_LIFT * (1 - cos(TAU * t / BREATH_PERIOD))
            val breath = wave(BREATH_PERIOD, -PI / 2)
            sy = 1 + BREATH_Y * breath
            sx = 1 - BREATH_X * breath
            if (!reducedMotion) {
                blink = blinkAt(seed, t).toDouble()
                val wander = wanderAt(seed, t)
                gazeX = wander.x.toDouble()
                gazeY = wander.y.toDouble()
            }
        }
    }
    if (gaze != null && gaze.weight > 0f && !happy) {
        val w = gaze.weight.coerceIn(0f, 1f).toDouble()
        gazeX += (gaze.x.coerceIn(-1f, 1f) - gazeX) * w
        gazeY += (gaze.y.coerceIn(-1f, 1f) - gazeY) * w
    }
    return FacePose(
        lift = lift.toFloat(), scaleX = sx.toFloat(), scaleY = sy.toFloat(), rollDeg = roll.toFloat(),
        gazeX = gazeX.toFloat(), gazeY = gazeY.toFloat(), blink = blink.toFloat(),
        squintL = squintL.toFloat(), squintR = squintR.toFloat(), happy = happy,
    )
}

private const val HALF = 0.5f

/** Pose part way from [a] to [b]; a change of eye shape swaps halfway, inside a blink. */
fun blendPoses(a: FacePose, b: FacePose, t: Float): FacePose {
    val k = t.coerceIn(0f, 1f)
    fun mix(x: Float, y: Float) = x + (y - x) * k
    var blink = mix(a.blink, b.blink)
    var happy = b.happy
    if (a.happy != b.happy) {
        happy = if (k < HALF) a.happy else b.happy
        blink = max(blink, 1 - abs(2 * k - 1))
    }
    return FacePose(
        lift = mix(a.lift, b.lift), scaleX = mix(a.scaleX, b.scaleX), scaleY = mix(a.scaleY, b.scaleY),
        rollDeg = mix(a.rollDeg, b.rollDeg), gazeX = mix(a.gazeX, b.gazeX), gazeY = mix(a.gazeY, b.gazeY),
        blink = blink, squintL = mix(a.squintL, b.squintL), squintR = mix(a.squintR, b.squintR), happy = happy,
    )
}

/** Length of a mood change, ms. */
const val MOOD_CHANGE_MS = 420L

/** Eased progress of a mood change from its elapsed time. */
fun moodProgress(elapsedMs: Long): Float = smooth(elapsedMs.toDouble() / MOOD_CHANGE_MS).toFloat()

/** The eased look toward a target: where the eyes point and how much attention the target has. */
data class FollowState(val x: Float, val y: Float, val attention: Float) {
    companion object {
        val Rest = FollowState(0f, 0f, 0f)
    }
}

private const val FOLLOW_TAU = 0.12f
private const val ATTEND_TAU = 0.3f
private const val MAX_STEP = 0.1f
private const val SETTLED = 0.002f

/** One easing step toward [target] (null: back to rest). Returns the next state and whether it still moves. */
fun followStep(state: FollowState, target: FaceGaze?, dt: Float, reduced: Boolean): Pair<FollowState, Boolean> {
    val goal = if (target != null) FollowState(target.x, target.y, 1f) else FollowState.Rest
    val step = dt.coerceIn(0f, MAX_STEP)
    fun ease(tau: Float) = if (reduced) 1f else 1f - exp(-step / tau)
    val k = ease(if (target != null) FOLLOW_TAU else ATTEND_TAU)
    val next = FollowState(
        x = state.x + (goal.x - state.x) * k,
        y = state.y + (goal.y - state.y) * k,
        attention = state.attention + (goal.attention - state.attention) * ease(ATTEND_TAU),
    )
    val moving = abs(goal.x - next.x) > SETTLED || abs(goal.y - next.y) > SETTLED || abs(goal.attention - next.attention) > SETTLED
    return (if (moving) next else goal) to moving
}

/** The look target a follow state gives the pose, or null once at rest. */
fun followGaze(state: FollowState): FaceGaze? {
    val a = state.attention.coerceIn(0f, 1f)
    return if (a > 0f) FaceGaze(state.x, state.y, a * a * (3 - 2 * a)) else null
}

// The web's live eyes in the 48-box: the engine's 4×11 pills in its 100-box, at the live scale (34 / 20).
private const val LEFT_EYE_X = 19f
private const val RIGHT_EYE_X = 29f
private const val EYE_Y = 22f
private const val LIVE_EYE_W = 2.4f
private const val LIVE_EYE_H = 6.4f
private const val GAZE_RANGE_X = 1.6f
private const val GAZE_RANGE_Y = 1.2f
private const val MIN_OPEN = 0.09f
private const val SQUINT_CLOSE = 0.4f
private const val MIN_OPEN_OF_WIDTH = 0.55f
private const val SHIFT_SHARE = 0.18f
private const val ARC_HALF_WIDTH = 0.72f
private const val ARC_BASE = 0.1f
private const val ARC_PEAK = 0.42f
private const val ARC_STROKE = 0.6f

/** Draws the live eyes for [pose] in a box of the current draw size: pills that blink and look, or happy arcs. */
fun DrawScope.drawLiveFace(color: Color, pose: FacePose) {
    val scale = size.width / SHAPE_BOX
    val w = LIVE_EYE_W
    val h = LIVE_EYE_H
    val dx = pose.gazeX * GAZE_RANGE_X
    val dy = pose.gazeY * GAZE_RANGE_Y
    listOf(LEFT_EYE_X to pose.squintL, RIGHT_EYE_X to pose.squintR).forEach { (x, squint) ->
        val cx = x + dx
        if (pose.happy) {
            val base = EYE_Y + dy + h * ARC_BASE
            val path = Path().apply {
                moveTo((cx - w * ARC_HALF_WIDTH) * scale, base * scale)
                quadraticTo(cx * scale, (EYE_Y + dy - h * ARC_PEAK) * scale, (cx + w * ARC_HALF_WIDTH) * scale, base * scale)
            }
            drawPath(path, color, style = Stroke(width = w * ARC_STROKE * scale, cap = StrokeCap.Round))
        } else {
            val open = max(h * max(MIN_OPEN, (1 - pose.blink) * (1 - squint * SQUINT_CLOSE)), w * MIN_OPEN_OF_WIDTH)
            val cy = EYE_Y + dy + (h - open) * SHIFT_SHARE
            val radius = min(w, open) / 2 * scale
            drawRoundRect(
                color,
                topLeft = Offset((cx - w / 2) * scale, (cy - open / 2) * scale),
                size = Size(w * scale, open * scale),
                cornerRadius = CornerRadius(radius, radius),
            )
        }
    }
}
