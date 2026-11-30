package ai.nomi.app.nav

/** Pops the top screen; the root stays. Returns whether anything was popped. */
fun MutableList<NomiRoute>.back(): Boolean {
    if (size <= ROOT_ONLY) return false
    removeAt(lastIndex)
    return true
}

/** A chat opened from a chat (the list-detail pane, a link inside a chat) replaces it instead of stacking up. */
fun MutableList<NomiRoute>.openChat(sessionId: String) = open(Chat(sessionId))

/** A project's phone screen on top of the Projects tab. */
fun MutableList<NomiRoute>.openProject(projectId: String) = open(ProjectDetail(projectId))

/**
 * The chat just made from [NewChat] takes its place on the stack, so back doesn't return to the blank one. A chat the
 * blank one was opened from goes too, the way a chat opened over a chat replaces it.
 */
fun MutableList<NomiRoute>.replaceWithChat(sessionId: String) {
    if (lastOrNull() !is NewChat) return openChat(sessionId)
    if (size > ROOT_ONLY + 1 && this[lastIndex - 1] is Chat) removeAt(lastIndex - 1)
    set(lastIndex, Chat(sessionId))
}

/** Goes to [route]: a [Chat] on top of a chat replaces it, a top-level route resets to Home + it. */
fun MutableList<NomiRoute>.open(route: NomiRoute) {
    when {
        route in TopLevelRoutes -> selectTopLevel(route)
        route is Chat && lastOrNull() is Chat -> set(lastIndex, route)
        lastOrNull() != route -> add(route)
    }
}

/**
 * A page opened from the You tab on a phone: it goes on top of You, so back returns there. (A plain [open] of Money or Reminders, which are
 * top-level routes, would reset the stack to Home.)
 */
fun MutableList<NomiRoute>.openFromYou(route: NomiRoute) {
    if (lastOrNull() != route) add(route)
}

/** The navigation bar: Home is the root, any other tab sits directly on it. */
fun MutableList<NomiRoute>.selectTopLevel(route: NomiRoute) {
    val target = if (route == Home) listOf(Home) else listOf(Home, route)
    if (this == target) return
    clear()
    addAll(target)
}

/** Signed out: only sign-in. Signed in: Home. */
fun MutableList<NomiRoute>.resetTo(route: NomiRoute) {
    clear()
    add(route)
}

/** The sidebar item a back stack belongs to (the route right above Home when the sidebar lists it, or Home). */
val List<NomiRoute>.currentTopLevel: NomiRoute
    get() = getOrNull(TAB_INDEX)?.takeIf { it in SidebarRoutes } ?: Home

private const val ROOT_ONLY = 1
private const val TAB_INDEX = 1
