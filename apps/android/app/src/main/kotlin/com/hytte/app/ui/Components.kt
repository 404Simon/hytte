package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicSecureTextField
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.KeyboardActionHandler
import androidx.compose.foundation.text.input.TextFieldDecorator
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.TextObfuscationMode
import androidx.compose.material3.CircularProgressIndicator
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
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.composables.icons.lucide.Eye
import com.composables.icons.lucide.EyeOff
import com.composables.icons.lucide.Lucide
import com.hytte.app.R

private val FieldShape = RoundedCornerShape(16.dp)

@Composable
fun RoundButton(
    icon: ImageVector,
    label: String,
    modifier: Modifier = Modifier,
    fill: Color = Color.Transparent,
    onClick: () -> Unit,
) = Box(
    modifier.size(40.dp).clip(CircleShape).background(fill).clickable(role = Role.Button, onClick = onClick),
    Alignment.Center,
) { Icon(icon, label, Modifier.size(20.dp), LocalPalette.current.ink) }

@Composable
fun PrimaryButton(
    label: String,
    modifier: Modifier = Modifier,
    busy: Boolean = false,
    onClick: () -> Unit,
) {
    val palette = LocalPalette.current
    Box(
        modifier.fillMaxWidth().height(48.dp).clip(CircleShape).background(palette.accent)
            .clickable(!busy, role = Role.Button, onClick = onClick),
        Alignment.Center,
    ) {
        if (busy) CircularProgressIndicator(Modifier.size(20.dp), palette.onAccent, 2.dp)
        else Text(label, color = palette.onAccent, style = Bold)
    }
}

@Composable
fun QuietButton(
    label: String,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    ink: Color = LocalPalette.current.ink,
    onClick: () -> Unit,
) = Box(
    modifier.fillMaxWidth().height(48.dp).clip(CircleShape).background(LocalPalette.current.hover)
        .clickable(enabled, role = Role.Button, onClick = onClick),
    Alignment.Center,
) { Text(label, color = ink, style = Bold) }

@Composable
fun SmallButton(label: String, modifier: Modifier = Modifier, enabled: Boolean = true, onClick: () -> Unit) = Text(
    label,
    modifier.clip(CircleShape).background(LocalPalette.current.hover)
        .clickable(enabled, role = Role.Button, onClick = onClick).padding(16.dp, 10.dp),
    style = Strong,
    maxLines = 1,
)

@Composable
fun TextLink(label: String, modifier: Modifier = Modifier, onClick: () -> Unit) = Box(
    modifier.height(48.dp).clip(CircleShape).clickable(role = Role.Button, onClick = onClick)
        .padding(horizontal = 16.dp),
    Alignment.Center,
) { Text(label, color = LocalPalette.current.soft, style = Strong) }

@Composable
fun Problem(message: String?) {
    Text(
        message ?: return,
        Modifier.semantics { liveRegion = LiveRegionMode.Assertive },
        LocalPalette.current.danger,
        style = SmallStrong,
    )
}

fun TextFieldState.filled() = text.trim().toString().ifEmpty { null }

@Composable
fun Field(
    state: TextFieldState,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    keyboard: KeyboardType = KeyboardType.Text,
    lines: TextFieldLineLimits = TextFieldLineLimits.SingleLine,
    onDone: (() -> Unit)? = null,
) {
    val palette = LocalPalette.current
    val interactions = remember { MutableInteractionSource() }
    val focused by interactions.collectIsFocusedAsState()
    val action = when {
        lines != TextFieldLineLimits.SingleLine -> ImeAction.Default
        onDone == null -> ImeAction.Next
        else -> ImeAction.Done
    }
    val isSecret = keyboard == KeyboardType.Password
    var isRevealed by remember { mutableStateOf(false) }
    val isProse = keyboard == KeyboardType.Text
    val capitals = if (isProse) KeyboardCapitalization.Sentences else KeyboardCapitalization.None
    val options = KeyboardOptions(capitals, isProse, keyboard, action)
    val handler = onDone?.let { KeyboardActionHandler { _ -> it() } }
    val style = Body.copy(color = palette.ink)
    val input = modifier.fillMaxWidth().semantics { contentDescription = label }
    val decorator = TextFieldDecorator { content ->
        Row(
            Modifier.heightIn(min = 48.dp).background(palette.field, FieldShape)
                .border(2.dp, if (focused) palette.accent else Color.Transparent, FieldShape),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.weight(1f).padding(16.dp, 12.dp), Alignment.CenterStart) {
                if (state.text.isEmpty()) Text(placeholder, color = palette.faint, maxLines = 1)
                content()
            }
            if (isSecret) RevealToggle(isRevealed) { isRevealed = it }
        }
    }
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(label, color = palette.soft, style = SmallStrong)
        if (isSecret) {
            BasicSecureTextField(
                state, input, textStyle = style, keyboardOptions = options, onKeyboardAction = handler,
                interactionSource = interactions, cursorBrush = SolidColor(palette.accent), decorator = decorator,
                textObfuscationMode = if (isRevealed) TextObfuscationMode.Visible else TextObfuscationMode.RevealLastTyped,
            )
        } else {
            BasicTextField(
                state, input, textStyle = style, keyboardOptions = options, onKeyboardAction = handler,
                lineLimits = lines, interactionSource = interactions,
                cursorBrush = SolidColor(palette.accent), decorator = decorator,
            )
        }
    }
}

@Composable
private fun RevealToggle(isRevealed: Boolean, change: (Boolean) -> Unit) = Box(
    Modifier.size(48.dp).clip(CircleShape).toggleable(isRevealed, role = Role.Switch, onValueChange = change),
    Alignment.Center,
) {
    Icon(
        if (isRevealed) Lucide.EyeOff else Lucide.Eye,
        stringResource(R.string.common_reveal),
        Modifier.size(20.dp),
        LocalPalette.current.soft,
    )
}

@Composable
fun IconRow(icon: ImageVector, modifier: Modifier = Modifier, content: @Composable () -> Unit) = Row(
    modifier,
    horizontalArrangement = Arrangement.spacedBy(14.dp),
) {
    Icon(icon, null, Modifier.padding(top = 2.dp).size(20.dp), LocalPalette.current.soft)
    content()
}

@Composable
fun Badge(count: Int, modifier: Modifier) {
    if (count == 0) return
    val palette = LocalPalette.current
    Box(
        modifier.height(18.dp).widthIn(min = 18.dp).background(palette.accent, CircleShape).padding(horizontal = 4.dp),
        Alignment.Center,
    ) { Text("$count", color = palette.onAccent, style = TinyStrong) }
}
