package ai.nomi.designsystem.shape

import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

// Reference values come from open-bot-avatar 0.2.1 (the engine behind frontend-new's live Mascot), seed "nomi".
class LiveFaceTest {
    private val seed = faceSeed("nomi")

    private fun near(expected: Double, actual: Float, tolerance: Double = 1e-4) =
        assertTrue(abs(expected - actual) < tolerance, "expected $expected, got $actual")

    @Test
    fun seedAndNoiseMatchTheWebEngine() {
        assertEquals(-1448085420, seed)
        near(0.4498071374837309, faceNoise(seed, 0))
        near(0.4864115407690406, faceNoise(seed, 7))
        near(0.7007155022583902, faceNoise(seed, 1001))
    }

    @Test
    fun blinksWhenTheWebEngineBlinks() {
        near(0.0, blinkAt(seed, 1.234))
        near(0.6840563982599076, blinkAt(seed, 1.85))
        near(0.9999572386797239, blinkAt(seed, 1.9))
        near(0.0, blinkAt(seed, 7.77))
    }

    @Test
    fun theEyesWanderWhereTheWebEnginesDo() {
        val early = wanderAt(seed, 0.0)
        near(-0.1652713439427316, early.x)
        near(0.1970362020190805, early.y)
        val later = wanderAt(seed, 4.0)
        near(0.4319696109741926, later.x)
        near(-0.1645176982274279, later.y)
    }

    @Test
    fun happyHopsWithArcEyes() {
        val pose = facePose(seed, 1.0, FaceMood.Happy, gaze = null, reducedMotion = false)
        assertTrue(pose.happy)
        near(-2.9969113234818776, pose.lift)
        near(4.152237092143265, pose.rollDeg)
        near(1.0280960436576425, pose.scaleY)
    }

    @Test
    fun thinkingLooksUpAndSquints() {
        val pose = facePose(seed, 2.0, FaceMood.Thinking, gaze = null, reducedMotion = false)
        assertFalse(pose.happy)
        near(0.846520042371224, pose.gazeX)
        near(-0.8, pose.gazeY)
        near(0.22, pose.squintL)
        near(0.4174851043614894, pose.squintR)
    }

    @Test
    fun reducedMotionHoldsStill() {
        val pose = facePose(seed, 3.0, FaceMood.Idle, gaze = null, reducedMotion = true)
        assertEquals(0f, pose.blink)
        assertEquals(0f, pose.lift)
        assertEquals(0f, pose.gazeX)
    }

    @Test
    fun aLookTargetWinsOverWandering() {
        val pose = facePose(seed, 4.0, FaceMood.Idle, gaze = FaceGaze(x = -1f, y = 0.5f, weight = 1f), reducedMotion = false)
        near(-1.0, pose.gazeX)
        near(0.5, pose.gazeY)
    }

    @Test
    fun aMoodChangeSwapsTheEyesInsideABlink() {
        val idle = facePose(seed, 1.0, FaceMood.Idle, gaze = null, reducedMotion = false)
        val happy = facePose(seed, 1.0, FaceMood.Happy, gaze = null, reducedMotion = false)
        val halfway = blendPoses(idle, happy, 0.5f)
        near(1.0, halfway.blink)
        val done = blendPoses(idle, happy, 1f)
        assertTrue(done.happy)
    }

    @Test
    fun followingEasesTowardTheTargetAndBackToRest() {
        var state = FollowState.Rest
        repeat(30) { state = followStep(state, FaceGaze(1f, 0f), dt = 1f / 60f, reduced = false).first }
        assertTrue(state.x > 0.9f && state.attention > 0.7f)
        repeat(240) { state = followStep(state, null, dt = 1f / 60f, reduced = false).first }
        assertEquals(FollowState.Rest, state)
    }
}
