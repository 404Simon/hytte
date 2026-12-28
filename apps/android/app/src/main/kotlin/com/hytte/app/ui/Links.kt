package com.hytte.app.ui

import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink

private val Address = Regex("""https?://[^\s<>()"]*[^\s<>()".,;:!?]""")
private val Underlined = TextLinkStyles(SpanStyle(textDecoration = TextDecoration.Underline))

fun linkTo(url: String, label: String) = buildAnnotatedString {
    withLink(LinkAnnotation.Url(url, Underlined)) { append(label) }
}

fun withLinks(text: String): AnnotatedString = buildAnnotatedString {
    append(text)
    linksIn(text).forEach { addLink(LinkAnnotation.Url(text.substring(it), Underlined), it.first, it.last + 1) }
}

fun linksIn(text: String) = Address.findAll(text).map { it.range }.toList()
