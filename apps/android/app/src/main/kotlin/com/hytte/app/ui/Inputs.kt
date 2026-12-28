package com.hytte.app.ui

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.composables.icons.lucide.ChevronDown
import com.composables.icons.lucide.Lucide

@Composable
fun Labelled(label: String, content: @Composable ColumnScope.() -> Unit) = Column(
    verticalArrangement = Arrangement.spacedBy(8.dp),
) {
    Text(label, color = LocalPalette.current.soft, style = SmallStrong)
    content()
}

@Composable
fun Line(label: String, content: @Composable () -> Unit) = Row(
    Modifier.fillMaxWidth().heightIn(min = 44.dp),
    Arrangement.spacedBy(12.dp),
    Alignment.CenterVertically,
) {
    Text(label, Modifier.weight(1f), style = Strong)
    content()
}

@Composable
fun Toggle(label: String, isOn: Boolean, change: (Boolean) -> Unit) {
    val palette = LocalPalette.current
    val knob by animateDpAsState(if (isOn) 23.dp else 3.dp, label = "knob")
    Row(
        Modifier.fillMaxWidth().heightIn(min = 48.dp).toggleable(isOn, role = Role.Switch, onValueChange = change),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Text(label, Modifier.weight(1f), style = Strong)
        Box(Modifier.size(48.dp, 28.dp).background(if (isOn) palette.accent else palette.lifted, CircleShape)) {
            Spacer(Modifier.offset(knob, 3.dp).size(22.dp).background(palette.panel, CircleShape))
        }
    }
}

@Composable
fun ValueButton(label: String, value: String, onClick: () -> Unit) = Text(
    value,
    Modifier.clip(CircleShape).background(LocalPalette.current.hover).clickable(role = Role.Button, onClick = onClick)
        .semantics { contentDescription = "$label: $value" }.padding(16.dp, 10.dp),
    style = Strong,
)

@Composable
fun <T> Select(label: String, value: T, options: List<T>, text: @Composable (T) -> String, choose: (T) -> Unit) = Box {
    var isOpen by remember { mutableStateOf(false) }
    val palette = LocalPalette.current
    val shown = text(value)
    Row(
        Modifier.height(44.dp).clip(CircleShape).background(palette.hover)
            .clickable(role = Role.DropdownList) { isOpen = true }
            .semantics { contentDescription = "$label: $shown" }.padding(start = 16.dp, end = 12.dp),
        Arrangement.spacedBy(8.dp),
        Alignment.CenterVertically,
    ) {
        Text(shown, style = Strong)
        Icon(Lucide.ChevronDown, null, Modifier.size(16.dp), palette.soft)
    }
    DropdownMenu(isOpen, { isOpen = false }, shape = RoundedCornerShape(16.dp), containerColor = palette.popup) {
        options.forEach { option ->
            DropdownMenuItem(
                { Text(text(option), style = if (option == value) Bold else Body) },
                onClick = {
                    isOpen = false
                    choose(option)
                },
            )
        }
    }
}

@Composable
fun Choice(options: List<String>, chosen: Int, choose: (Int) -> Unit) {
    val palette = LocalPalette.current
    Row(Modifier.fillMaxWidth().background(palette.hover, CircleShape).padding(3.dp).selectableGroup()) {
        options.forEachIndexed { index, option ->
            val isChosen = index == chosen
            Box(
                Modifier.weight(1f).height(38.dp).clip(CircleShape)
                    .background(if (isChosen) palette.ink else Color.Transparent)
                    .selectable(isChosen, role = Role.RadioButton) { choose(index) },
                Alignment.Center,
            ) { Text(option, color = if (isChosen) palette.panel else palette.soft, style = SmallBold) }
        }
    }
}

@Composable
fun Chip(label: String, isChosen: Boolean, action: Modifier, color: String? = null) {
    val palette = LocalPalette.current
    val tones = remember(palette, color) { color?.let { tones(palette, it) } }
    val fill = if (isChosen) tones?.slab ?: palette.ink else palette.hover
    val ink = if (isChosen) tones?.ink ?: palette.panel else palette.ink
    Row(
        Modifier.height(40.dp).clip(CircleShape).background(fill).then(action).padding(horizontal = 16.dp),
        Arrangement.spacedBy(8.dp),
        Alignment.CenterVertically,
    ) {
        if (tones != null) Spacer(Modifier.size(12.dp).background(tones.bar, RoundedCornerShape(4.dp)))
        Text(label, color = ink, style = Strong, maxLines = 1)
    }
}
