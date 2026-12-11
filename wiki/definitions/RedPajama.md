---
type: definition
kind: object
family: dataset
aliases: [RedPajama-V1, RedPajama-Data-1T]
summary: "An open reproduction of the pretraining corpus of LLaMA-1: about 1.2 trillion tokens of text and code from seven sources, released as RedPajama-V1."
axis: data
source: "[[weber2024redpajama]]"
locator: "Section 3.1; Table 2"
built-from: "[[C4]]"
modality: text
task: "Language model pretraining: the documents of the corpus are the inputs, with no labels."
examples:
classes:
input-size: "Documents of plain text of varying length; the paper gives no fixed size for one document and reports the size of the corpus as token counts (Table 2)."
synthetic: no
review: draft
---

**RedPajama**, released as RedPajama-V1 (on Hugging Face as RedPajama-Data-1T), is an open reproduction of the pretraining corpus that the [[LLaMA]] technical report describes, built from the seven sources that the report names — English Common Crawl, [[C4]], GitHub, Wikipedia, books from the PG19 subset of Project Gutenberg, arXiv and Stack Exchange — with Books3 removed after a copyright takedown. The paper counts 878 billion tokens of Common Crawl, 175 billion of C4, 59 billion of GitHub, 26 billion of books, 28 billion of arXiv, 24 billion of Wikipedia and 20 billion of Stack Exchange, about 1.2 trillion tokens in all (Table 2). Where the LLaMA report leaves the construction of a source unstated, the paper records its own choice: five English Common Crawl snapshots from 2019 to 2023, filtered with the CCNet pipeline and a fastText classifier trained on Wikipedia references, keeping documents that score at least 0.25; the English C4 from Hugging Face; GitHub files under Apache, BSD or MIT licences, filtered by line length, the proportion of alphanumeric characters and a whitelist of file extensions; the Wikipedia dump of 2023-03-20; the PG19 subset of Project Gutenberg with near duplicates removed by SimHash, after Books3 was taken down for copyright; arXiv LaTeX sources with preambles, comments and bibliographies removed and macros expanded; and the posts of the 28 largest Stack Exchange sites, grouped into question–answer pairs with the answers ordered by score. The corpus is released as JSON Lines shards on Hugging Face.

```quote
The pretraining data of the LLaMA training corpus are drawn from seven datasets: English CommonCrawl, C4, GitHub, Wikipedia, Books (Project Gutenberg and Books3), ArXiv, and Stack Exchange. [...] These steps together resulted in a dataset of approximately 1.2 Trillion tokens. Table 2 summarizes these datasets and the token counts.
```

## Remarks

- The paper also releases a second, separate corpus, RedPajama-V2, which this entry does not describe: the web-extracted text of all 84 monthly Common Crawl snapshots from 2014 to April 2023 in five languages, 113.3 billion documents and an estimated 123.7 trillion tokens, with quality signals for a 50-trillion-token subset of the documents (Section 4, Table 3). The numbers above are RedPajama-V1's.
- The paper reports no number of documents for RedPajama-V1, only token counts, so `examples` is empty.
- The paper's books slice is built from the PG19 subset of Project Gutenberg, with near duplicates removed by SimHash; the paper says that it originally included Books3 as well but took it down for copyright, and Table 2 gives the slice as 26 billion tokens without saying whether the count predates the takedown (Section 3.1).
- The licence of the aggregated dataset is ODC-By-1.0, and the paper refers to the licence of each constituent source for that source's data (Appendix E, Appendix F). The dataset family has no `license` property.
- The [Hugging Face card of RedPajama-Data-1T](https://huggingface.co/datasets/togethercomputer/RedPajama-Data-1T) gives the same 1.2-trillion-token total but omits the books row from its table of slices.
