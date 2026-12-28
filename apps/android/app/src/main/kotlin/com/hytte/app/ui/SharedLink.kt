package com.hytte.app.ui

import android.content.ClipData
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.toClipEntry
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import kotlinx.coroutines.launch

@Composable
fun SharedLinkSheet(title: String, text: String, link: String, close: () -> Unit) = Sheet(title, close) {
    Text(text)
    LinkField(link)
}

@Composable
fun LinkField(link: String) {
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    var isCopied by remember { mutableStateOf(false) }
    SelectionContainer {
        Text(link, Modifier.fillMaxWidth().background(LocalPalette.current.field, RoundedCornerShape(16.dp)).padding(16.dp, 12.dp))
    }
    PrimaryButton(stringResource(if (isCopied) R.string.common_copied else R.string.common_copyLink)) {
        scope.launch {
            clipboard.setClipEntry(ClipData.newPlainText(link, link).toClipEntry())
            isCopied = true
        }
    }
}
