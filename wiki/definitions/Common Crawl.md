---
type: definition
kind: object
family: dataset
summary: "The Common Crawl Foundation's open archive of monthly web crawls, from which many pretraining corpora are filtered."
axis: data
source: "[[wenzek2020ccnet]]"
locator: "Section 1 and Section 3"
modality: text
synthetic: no
review: draft
---

**Common Crawl** is an open archive of web crawls that the Common Crawl Foundation, a nonprofit organization founded in 2007 by Gil Elbaz, collects and publishes for anyone to use ([the Foundation's page](https://commoncrawl.org/about)). Data has been gathered since 2008; crawls are published approximately once a month, each typically holding more than two billion web pages; and the whole archive is more than 10 petabytes, hosted on Amazon Web Services and free to download ([the Foundation's page](https://commoncrawl.org/about)). It is a non-curated corpus: each release is a snapshot of the web obtained by randomly exploring and sampling URLs, the pages come in many languages and of very different quality, there is little content overlap between successive snapshots, and, at the time of the paper, the complete archive consisted of petabytes of data collected over 8 years of web crawling ([[wenzek2020ccnet]], Section 3). Each page is published in three formats: the raw crawl data including the full HTTP responses (WARC), the plaintext content extracted from the crawled HTML (WET), and the metadata extracted from the WARC records including HTTP headers and link graphs (WAT) ([[wenzek2020ccnet]], Section 3; [the Foundation's page](https://commoncrawl.org/about)). The Foundation also publishes host-level and domain-level web graphs computed from the hyperlinks of the crawls ([the Foundation's page](https://commoncrawl.org/about)). The Foundation reports that a 2024 Mozilla Foundation study found that at least 64% of 47 large language models published between 2019 and 2023 were trained on filtered versions of Common Crawl data ([the Foundation's page](https://commoncrawl.org/about)).

```quote
Common Crawl is a massive non-curated dataset of webpages in many languages, mixed together in temporal snapshots of the web. [...] Every month, Common Crawl releases a snapshot of the web obtained by randomly exploring and sampling URLs. Each webpage is made available different formats: raw (WARC), UTF-8 text (WET), and meta-data (WAT). There is little content overlap between monthly snapshots. The complete archive consists of petabytes of data collected over $8$ years of web crawling.
```

## Remarks

- Common Crawl is the Common Crawl Foundation's corpus, and the paper that this entry takes its passage from cites the Foundation's own page rather than a publication that introduces the archive. The entry rests on that paper, whose first and third sections describe the archive, and on the Foundation's page, which it cites by its address and which gives the founding date, the size of the archive now and the formats in their current wording.
- `examples` is left empty: [[wenzek2020ccnet]] counts pages per snapshot (approximately 3 billion web pages in 20 to 30TB of plain text, Section 3.1) and counted 60 dumps of Common Crawl at the time of writing (Section 5.1), and the Foundation gives "more than two billion" pages for a crawl; neither states how many pages the whole archive holds, which grows with every monthly crawl.
- `input-size` is left empty: an example is a web page of variable length, and neither source gives a size for one page.
- `task` and `classes` are left empty: neither source gives the archive a prediction task or a label space. The corpora on which language models are pretrained are the filtered versions of it that third parties build, and their entries, such as [[C4]] and [[FineWeb]], are filled from their own sources rather than from this archive; [[C4]] leaves `task` empty because its source calls the corpus unlabeled text data with no prediction task of its own.
- `modality` is `text` for the WET extracts that pretraining corpora are built from, as the quote's third sentence gives them. The archive also holds the raw HTTP responses of the WARC format, the metadata of the WAT format and the web graphs, which this property does not describe.
- `synthetic` is `no`: the pages are crawled from the web rather than generated.
- The quote combines the sentence of Section 1 that says what the corpus is with the passage of Section 3 that describes its releases, with `[...]` between them.
