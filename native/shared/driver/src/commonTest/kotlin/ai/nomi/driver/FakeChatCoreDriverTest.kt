package ai.nomi.driver

import app.cash.turbine.test
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals

class FakeChatCoreDriverTest {
    @Test
    fun observeSnapshotEmitsInitialRefetchesOnMatchingEventAndOnGap() = runTest {
        val driver = FakeChatCoreDriver()
        driver.start()
        var version = 1
        driver.setSnapshotProvider { query, seq ->
            when (query) {
                is SnapshotQuery.Chats -> SnapshotData.Chats(
                    ChatsSnapshot(
                        filter = query.filter,
                        sessions = emptyList(),
                        activeAgentActivities = emptyList(),
                    ),
                )
                SnapshotQuery.NotificationCounts -> SnapshotData.NotificationCounts(
                    NotificationCountsSnapshot(unread = version.toLong(), total = seq),
                )
                else -> SnapshotData.NotificationCounts(NotificationCountsSnapshot())
            }
        }

        driver.observeSnapshot(
            query = SnapshotQuery.NotificationCounts,
            extract = { (it as? SnapshotData.NotificationCounts)?.value },
            shouldRefresh = { it.eventType == DomainEventType.NotificationsUpdated },
        ).test {
            assertEquals(NotificationCountsSnapshot(unread = 1, total = 0), awaitItem())

            version = 2
            driver.emitEvent(
                type = DomainEventType.PreferencesUpdated,
                payload = DomainEvent.PreferencesUpdated,
            )
            expectNoEvents()

            version = 3
            driver.emitEvent(
                type = DomainEventType.NotificationsUpdated,
                payload = DomainEvent.NotificationsUpdated(unreadCount = 3),
            )
            assertEquals(NotificationCountsSnapshot(unread = 3, total = 2), awaitItem())

            version = 4
            driver.emitGap(expectedAfterSeq = 1, earliestAvailableSeq = 2, latestSeq = 2)
            assertEquals(NotificationCountsSnapshot(unread = 4, total = 2), awaitItem())
            cancelAndIgnoreRemainingEvents()
        }
    }
}
