package com.hytte.app.ui

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldDecorator
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import com.composables.icons.lucide.ArrowLeft
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Search
import com.composables.icons.lucide.SlidersHorizontal
import com.hytte.app.R
import com.hytte.app.client.EventSearch
import com.hytte.app.client.FoundView
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.Tile
import com.hytte.app.client.countFilters
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.withContext

private const val STEP = 30

@Composable
fun SearchPage(frame: PageFrame, open: (OccurrenceId) -> Unit) {
    val copy = LocalCopy.current
    val now = LocalNow.current
    val text = remember { TextFieldState() }
    var filters by remember { mutableStateOf(NoFilters) }
    var isFiltering by remember { mutableStateOf(false) }
    var limit by remember { mutableIntStateOf(STEP) }
    val members = fetched { allMembers() }.orEmpty()
    val search by produceState<EventSearch?>(null, copy, members) { value = copy.search(members) }
    val found by produceState<FoundView?>(null, search, filters, limit) {
        snapshotFlow { "${text.text}" }.collectLatest { words ->
            value = withContext(Dispatchers.Default) { search?.find(words, filters, now, limit.toUInt()) }
        }
    }
    Column(
        Modifier.fillMaxSize().background(LocalPalette.current.panel).imePadding()
            .then(if (frame.wide) Modifier else Modifier.statusBarsPadding()),
    ) {
        SearchBar(text, countFilters(filters).toInt(), isFiltering, frame.back) { isFiltering = !isFiltering }
        LazyColumn(
            Modifier.weight(1f),
            contentPadding = PaddingValues(16.dp, 0.dp, 16.dp, frame.bottom),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (isFiltering) {
                item("filters") {
                    SearchFilters(filters, search) {
                        filters = it
                        limit = STEP
                    }
                }
            }
            results(found, limit, open) { limit += STEP }
        }
    }
}

private fun LazyListScope.results(found: FoundView?, limit: Int, open: (OccurrenceId) -> Unit, showMore: () -> Unit) {
    when (found?.count?.toInt()) {
        null -> item("hint") { Hint(R.string.search_hint) }
        0 -> item("hint") { Hint(R.string.search_nothing) }
        else -> {
            tiles(R.string.search_upcoming, found.upcoming, open)
            tiles(R.string.search_past, found.past, open)
            if (found.count.toInt() > limit) {
                item("more") {
                    QuietButton(stringResource(R.string.search_more), Modifier.padding(top = 8.dp), onClick = showMore)
                }
            }
        }
    }
}

private fun LazyListScope.tiles(@StringRes title: Int, tiles: List<Tile>, open: (OccurrenceId) -> Unit) {
    if (tiles.isEmpty()) return
    item(title) {
        Text(
            stringResource(title),
            Modifier.padding(top = 8.dp).semantics { heading() },
            LocalPalette.current.soft,
            style = SmallBold,
        )
    }
    items(tiles, { it.id }) { tile -> DatedTileCard(tile) { open(tile.id) } }
}

@Composable
private fun Hint(@StringRes text: Int) =
    Text(stringResource(text), Modifier.padding(vertical = 12.dp), LocalPalette.current.faint)

@Composable
private fun SearchBar(
    text: TextFieldState,
    filterCount: Int,
    isFiltering: Boolean,
    back: () -> Unit,
    toggleFilters: () -> Unit,
) = Row(
    Modifier.fillMaxWidth().padding(8.dp, 12.dp),
    Arrangement.spacedBy(4.dp),
    Alignment.CenterVertically,
) {
    val palette = LocalPalette.current
    RoundButton(Lucide.ArrowLeft, stringResource(R.string.common_back), onClick = back)
    SearchField(text, Modifier.weight(1f))
    Box {
        RoundButton(
            Lucide.SlidersHorizontal,
            stringResource(R.string.search_filters),
            fill = if (isFiltering) palette.hover else Color.Transparent,
            onClick = toggleFilters,
        )
        Badge(filterCount, Modifier.align(Alignment.TopEnd))
    }
}

@Composable
private fun SearchField(text: TextFieldState, modifier: Modifier) {
    val palette = LocalPalette.current
    val label = stringResource(R.string.search_field)
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    LaunchedEffect(Unit) { focus.requestFocus() }
    BasicTextField(
        text,
        modifier.focusRequester(focus).semantics { contentDescription = label },
        textStyle = Body.copy(color = palette.ink),
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        onKeyboardAction = { keyboard?.hide() },
        lineLimits = TextFieldLineLimits.SingleLine,
        cursorBrush = SolidColor(palette.accent),
        decorator = TextFieldDecorator { content ->
            Row(
                Modifier.height(48.dp).background(palette.hover, CircleShape).padding(horizontal = 16.dp),
                Arrangement.spacedBy(12.dp),
                Alignment.CenterVertically,
            ) {
                Icon(Lucide.Search, null, Modifier.size(20.dp), palette.soft)
                Box(Modifier.weight(1f)) {
                    if (text.text.isEmpty()) Text(label, color = palette.faint, maxLines = 1)
                    content()
                }
            }
        },
    )
}
