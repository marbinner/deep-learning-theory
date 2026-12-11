---
type: definition
kind: object
family: dataset
summary: "A corpus of 8,013,769 English web pages collected from links posted on Reddit, an open source effort to reproduce OpenAI's WebText."
axis: data
source: "[[Gokaslan and Cohen 2019]]"
locator: "Summary; the sections Open WebText, Next Steps and Licensing"
modality: text
examples: 8013769
synthetic: no
review: draft
---

**OpenWebText** is a corpus of English web pages, released by Aaron Gokaslan and Vanya Cohen of Brown University as an open source effort to reproduce OpenAI's WebText dataset: 8,013,769 documents holding 38 GB of text, 40 GB in SI units ([[Gokaslan and Cohen 2019]], Summary and the section Open WebText). Each document is a web page reached from a URL posted on Reddit: the URLs of the Reddit submissions dataset are deduplicated, filtered to exclude non-HTML content and shuffled, the pages are downloaded and their text extracted with the `newspaper` Python package, non-English pages are removed with Facebook FastText, near-duplicate documents are removed by locality-sensitive hashing of 5-grams at a similarity above 0.5, and documents of fewer than 128 tokens are discarded. The source licenses the packaging of the corpus under CC0, states that it owns none of the text, and says that it hopes the dataset will encourage further work on reproducing GPT-2.

```quote
Today we’re announcing the release of a beta version of Open WebText – an open source effort to reproduce OpenAI’s WebText dataset, as detailed here. This distribution was created by Aaron Gokaslan and Vanya Cohen of Brown University. [...] We started by extracting all Reddit post urls from the Reddit submissions dataset. These links were deduplicated, filtered to exclude non-html content, and then shuffled randomly. [...] This left 38GB of text data (40GB using SI units) from 8,013,769 documents. [...] We hope that the availability of this dataset encourages further work into reproducing GPT-2 and proves useful for other projects beyond. [...] We do not own any of the text from which these data has been extracted. We license the actual packaging of these parallel data under the Creative Commons CC0 license (“no rights reserved”)
```

## Remarks

- The source states no token count, no split into training and validation sets, and no prediction task of its own, so `task` and `classes` are empty: it states neither. The source gives one size for a single document, the minimum of 128 tokens that its filter keeps, and no size for a whole document, so `input-size` is empty too.
- The 38 GB is the size of the text as released; the source gives the number of documents but not the number of tokens.
- The corpus is English because the source filters non-English pages out; it says nothing about the language of the Reddit submissions from which the URLs are taken.
- The page announces a beta release and describes no later version of the corpus.
