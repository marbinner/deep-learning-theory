---
type: paper
title: "OpenWebText Corpus"
authors: [Aaron Gokaslan, Vanya Cohen]
year: 2019
venue: "OpenWebTextCorpus project page"
url: "http://Skylion007.github.io/OpenWebTextCorpus"
aliases: ["OpenWebText Corpus", "Gokaslan and Cohen 2019"]
summary: "Announces and describes the beta release of OpenWebText, an open source effort to reproduce OpenAI's WebText, built from web pages linked from Reddit, with 8,013,769 documents and 38 GB of text."
review: draft
---

## What it shows

- Announces the release of a beta version of Open WebText, "an open source effort to reproduce OpenAI's WebText dataset", created by Aaron Gokaslan and Vanya Cohen of Brown University, and says that the availability of the dataset is meant to encourage further work on reproducing GPT-2 (Summary, Next Steps).
- Describes how the corpus is built: all Reddit post URLs are taken from the Reddit submissions dataset, deduplicated, filtered to exclude non-HTML content and shuffled; the pages are downloaded in parallel and their text extracted with the `newspaper` Python package; non-English pages are filtered out with Facebook FastText; near-duplicate documents are removed by locality-sensitive hashing, with documents hashed into sets of 5-grams and those above a similarity of 0.5 discarded; the remaining documents are tokenized and those with fewer than 128 tokens removed (the section Open WebText).
- Gives the size of the result as 38 GB of text data, 40 GB in SI units, from 8,013,769 documents (the section Open WebText).
- Licenses the packaging of the data under the Creative Commons CC0 licence, states that the authors own none of the text, and gives a notice-and-take-down policy (Licensing).

## Limits

- The page is a short announcement of a beta release, not a paper: it reports no token count, no split into training and validation sets, no evaluation of a model trained on the corpus, and no prediction task for which the corpus is intended beyond reproducing GPT-2.
- It gives no size for a single document beyond the minimum of 128 tokens that its filter keeps.
