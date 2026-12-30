package net.kuyawa.apex

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.w3c.dom.Element
import org.w3c.dom.Node
import org.xml.sax.InputSource
import java.io.ByteArrayOutputStream
import java.io.StringReader
import java.net.HttpURLConnection
import java.net.URL
import javax.xml.parsers.DocumentBuilderFactory

private const val MAX_FEED_BYTES = 2_000_000
private const val MAX_FEED_SUMMARY = 900
private const val MAX_FEED_ARTICLES = 50
private const val FEED_TIMEOUT_MS = 20_000

data class FeedArticle(
    val title: String,
    val date: String,
    val summary: String,
    val link: String,
)

/** Internet-gated RSS/Atom fetching for AppScript's `apex.feed.fetch` builtin. */
object FeedHost {
    @Volatile
    var internetGranted: Boolean = false

    /**
     * Returns `[status, titles, dates, links, summaries]`.
     *
     * Failures become a status message rather than an action failure so the
     * feed screen can show why a refresh did not produce articles.
     */
    fun fetchValue(url: String): Value.ListValue {
        if (!internetGranted) {
            return feedValue(
                "Internet access is off for this run. Reopen Feed Reader and turn on Internet access in App Review.",
                emptyList(),
            )
        }
        return try {
            val text = runBlocking(Dispatchers.IO) { fetchText(url) }
            val articles = parseFeedXml(text, url)
            val status = when (articles.size) {
                0 -> "The feed returned no articles."
                1 -> "Loaded 1 article. Select it to read."
                else -> "Loaded ${articles.size} articles. Select a headline to read."
            }
            feedValue(status, articles)
        } catch (e: Exception) {
            feedValue("Could not refresh: ${e.message ?: "request failed"}", emptyList())
        }
    }

    private fun fetchText(urlText: String): String {
        val url = URL(urlText)
        if (url.protocol != "https") throw ApexError("only HTTPS feed URLs are allowed")
        val connection = (url.openConnection() as HttpURLConnection).apply {
            connectTimeout = FEED_TIMEOUT_MS
            readTimeout = FEED_TIMEOUT_MS
            instanceFollowRedirects = true
            setRequestProperty("User-Agent", "APEX FeedReader/0.2")
            setRequestProperty(
                "Accept",
                "application/rss+xml, application/atom+xml, application/xml, text/xml;q=0.9, */*;q=0.1",
            )
        }
        try {
            val code = connection.responseCode
            if (code != 200) throw ApexError("the server returned HTTP $code")
            val output = ByteArrayOutputStream()
            val buffer = ByteArray(8192)
            var total = 0
            connection.inputStream.use { input ->
                while (true) {
                    val count = input.read(buffer)
                    if (count < 0) break
                    total += count
                    if (total > MAX_FEED_BYTES) throw ApexError("the feed is too large")
                    output.write(buffer, 0, count)
                }
            }
            return String(output.toByteArray(), Charsets.UTF_8)
        } finally {
            connection.disconnect()
        }
    }
}

private fun feedValue(status: String, articles: List<FeedArticle>): Value.ListValue =
    Value.ListValue(listOf(
        Value.TextValue(status),
        Value.ListValue(articles.map { Value.TextValue(it.title) }),
        Value.ListValue(articles.map { Value.TextValue(it.date) }),
        Value.ListValue(articles.map { Value.TextValue(it.link) }),
        Value.ListValue(articles.map { Value.TextValue(it.summary) }),
    ))

internal fun parseFeedXml(xml: String, baseUrl: String): List<FeedArticle> {
    val factory = DocumentBuilderFactory.newInstance().apply {
        isNamespaceAware = false
        runCatching { isExpandEntityReferences = false }
        runCatching { isXIncludeAware = false }
        runCatching { setFeature("http://apache.org/xml/features/disallow-doctype-decl", true) }
        runCatching { setFeature("http://xml.org/sax/features/external-general-entities", false) }
        runCatching { setFeature("http://xml.org/sax/features/external-parameter-entities", false) }
        runCatching { setFeature("http://apache.org/xml/features/nonvalidating/load-external-dtd", false) }
    }
    val document = factory.newDocumentBuilder().parse(InputSource(StringReader(xml)))
    val root = document.documentElement ?: throw ApexError("the feed has no XML root")
    val rootName = localName(root.nodeName)
    if (rootName !in setOf("rss", "feed", "rdf")) {
        throw ApexError("this URL did not return an RSS or Atom feed")
    }
    val nodes = document.getElementsByTagName(if (rootName == "feed") "entry" else "item")
    val articles = mutableListOf<FeedArticle>()
    for (index in 0 until nodes.length) {
        val item = nodes.item(index) as? Element ?: continue
        val children = directChildren(item)
        val title = collapseWhitespace(children.firstOrNull { localName(it.nodeName) == "title" }?.textContent.orEmpty())
        val link = findArticleLink(children)?.let { resolveFeedLink(baseUrl, it) }.orEmpty()
        val rawDate = listOf("published", "pubdate", "updated")
            .firstNotNullOfOrNull { name ->
                children.firstOrNull { localName(it.nodeName) == name }?.textContent?.trim()?.ifEmpty { null }
            }.orEmpty()
        val rawSummary = listOf("summary", "description", "content")
            .firstNotNullOfOrNull { name ->
                children.firstOrNull { localName(it.nodeName) == name }?.textContent?.trim()?.ifEmpty { null }
            }.orEmpty()
        if (title.isNotEmpty() && link.isNotEmpty() && isWebUrl(link)) {
            articles += FeedArticle(
                title = title,
                date = normalizeFeedDate(rawDate),
                summary = cleanFeedSummary(rawSummary),
                link = link,
            )
            if (articles.size >= MAX_FEED_ARTICLES) break
        }
    }
    return articles
}

private fun directChildren(element: Element): List<Element> {
    val children = mutableListOf<Element>()
    val nodes = element.childNodes
    for (index in 0 until nodes.length) {
        val node = nodes.item(index)
        if (node.nodeType == Node.ELEMENT_NODE) children += node as Element
    }
    return children
}

private fun findArticleLink(children: List<Element>): String? {
    val links = children.filter { localName(it.nodeName) == "link" }
    for (link in links) {
        val href = link.getAttribute("href").trim()
        val rel = link.getAttribute("rel").trim().lowercase()
        if (href.isNotEmpty() && (rel.isEmpty() || rel == "alternate")) return href
    }
    return links.firstNotNullOfOrNull { link ->
        if (link.getAttribute("href").isBlank()) link.textContent.trim().ifEmpty { null } else null
    }
}

private fun resolveFeedLink(baseUrl: String, link: String): String =
    runCatching { URL(URL(baseUrl), link).toString() }.getOrDefault(link.trim())

private fun isWebUrl(value: String): Boolean = runCatching {
    val protocol = URL(value).protocol
    protocol == "https" || protocol == "http"
}.getOrDefault(false)

private fun localName(name: String?): String =
    name.orEmpty().substringAfterLast(':').lowercase()

private fun collapseWhitespace(value: String): String =
    value.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }.joinToString(" ")

private fun cleanFeedSummary(value: String): String {
    val text = StringBuilder()
    var inTag = false
    for (character in value) {
        when {
            character == '<' -> { inTag = true; text.append(' ') }
            character == '>' -> inTag = false
            !inTag -> text.append(character)
        }
    }
    val decoded = decodeFeedNumericEntities(text.toString())
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&hellip;", "…")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
    val plain = collapseWhitespace(decoded)
    if (plain.equals("comments", ignoreCase = true)) return ""
    return if (plain.length > MAX_FEED_SUMMARY) plain.take(MAX_FEED_SUMMARY).trimEnd() + "…" else plain
}


private val feedNumericEntity = Regex("&#(?:[xX]([0-9a-fA-F]+)|(\\d+));")

private fun decodeFeedNumericEntities(value: String): String = feedNumericEntity.replace(value) { match ->
    val hex = match.groups[1]?.value
    val number = if (hex != null) hex.toLongOrNull(16) else match.groups[2]?.value?.toLongOrNull()
    val codePoint = number?.takeIf { it in 0..0x10FFFF }?.toInt()
    if (codePoint != null && Character.isValidCodePoint(codePoint)) {
        String(Character.toChars(codePoint))
    } else {
        match.value
    }
}

private val feedMonths = mapOf(
    "jan" to "01", "feb" to "02", "mar" to "03", "apr" to "04",
    "may" to "05", "jun" to "06", "jul" to "07", "aug" to "08",
    "sep" to "09", "oct" to "10", "nov" to "11", "dec" to "12",
)

private fun normalizeFeedDate(value: String): String {
    val raw = value.trim()
    if (raw.length >= 10 && raw[4] == '-' && raw[7] == '-' && raw.take(4).all { it.isDigit() }) {
        return raw.substring(0, 10)
    }
    val tokens = raw.split(Regex("\\s+"))
    for (index in 1 until tokens.size - 1) {
        val month = feedMonths[tokens[index].trimEnd(',').lowercase()] ?: continue
        val day = tokens[index - 1].trimEnd(',')
        val year = tokens[index + 1].trimEnd(',')
        if (day.isNotEmpty() && day.all { it.isDigit() } && year.length == 4 && year.all { it.isDigit() }) {
            return "$year-$month-${day.padStart(2, '0')}"
        }
    }
    return raw
}
