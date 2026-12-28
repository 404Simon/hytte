package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.offeredColors

@Composable
fun ColorField(chosen: String, choose: (String) -> Unit) = Labelled(stringResource(R.string.calendars_color)) {
    val palette = LocalPalette.current
    val offered = remember { offeredColors(chosen).map { it to tones(palette, it).bar } }
    FlowRow(
        Modifier.selectableGroup(),
        Arrangement.spacedBy(8.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        offered.forEach { (color, bar) ->
            val isChosen = color == chosen
            Box(
                Modifier.size(44.dp).clip(RoundedCornerShape(16.dp))
                    .border(3.dp, if (isChosen) bar else Color.Transparent, RoundedCornerShape(16.dp))
                    .selectable(isChosen, role = Role.RadioButton) { choose(color) }
                    .semantics { contentDescription = color }.padding(6.dp)
                    .background(bar, RoundedCornerShape(10.dp)),
            )
        }
    }
}
