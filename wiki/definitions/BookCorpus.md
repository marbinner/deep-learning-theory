---
type: definition
kind: object
family: dataset
summary: BookCorpus is a collection of 11,038 free books written by unpublished authors, 74 million sentences and 985 million words, on which the source trains a sentence embedding.
axis: data
source: "[[zhu2015aligning]]"
locator: "Section 3, Table 2"
modality: text
examples: 11038
synthetic: no
review: draft
---

**BookCorpus** is a collection of 11,038 free books written by yet unpublished authors and downloaded from the web, each of more than 20K words, with books in 16 genres such as Romance, Fantasy, Science fiction and Teen. [[zhu2015aligning]] collected it to train a sentence-embedding model on contiguous text: its Table 2 gives 74,004,228 sentences, 984,846,357 words and 1,316,420 unique words, a mean of 13 and a median of 11 words per sentence. The corpus has no prediction task of its own.

```quote
In order to train our sentence similarity model we collected a corpus of 11,038 books from the web. These are free books written by yet unpublished authors. We only included books that had more than 20K words in order to filter out perhaps noisier shorter stories. The dataset has books in 16 different genres, e.g., Romance (2,865 books), Fantasy (1,479), Science fiction (786), Teen (430), etc. [...] Table 2 highlights the summary statistics of our book corpus.
```

## Remarks

- The numbers of the size come from the two sources the note points to, and they agree. Section 3 gives the 11,038 books, the filter of 20K words and the 16 genres; Table 2 gives the summary statistics of the corpus: 11,038 books, 74,004,228 sentences, 984,846,357 words, 1,316,420 unique words, a mean of 13 and a median of 11 words per sentence. The summary above gives the word count as 985 million, which is 984,846,357 rounded.
- The examples are the 11,038 books of the corpus, the unit the source counts and the unit the filter of 20K words is applied to; the 74,004,228 sentences and the 984,846,357 words are the sizes of the text those books hold.
- The text is collected, not generated: the books were downloaded from the web, so the note records `synthetic: no`.
- The source does not state the language of the books, though its examples are English titles and the sentences it prints are English; it states no task the corpus is for, since the corpus is a source of text for training a sentence embedding rather than a benchmark, so `task` is empty. The corpus is a collection of whole books, not of inputs of a fixed size, so `input-size` is empty, and it is not a classification dataset, so `classes` is empty.
- The source does not state a licence for the corpus.
