---
type: definition
kind: object
axis: data
source: "[[bolukbasi2021interpretability]]"
locator: "Section 3.1"
summary: Four English text corpora of different genres — Quora question pairs, Wikipedia passages, Wikipedia articles and book sentences — used as the inputs of a sentence-level analysis of BERT.
review: draft
---

**English sentence corpora** are the four collections of English sentences on which the sentence-level analysis of [[bolukbasi2021interpretability]] is run, each treated as one corpus:

- Quora Question Pairs (QQP), 164,246 questions from the question-answering website Quora;
- Question-answering Natural Language Inference (QNLI), 58,645 passages from Wikipedia;
- Wikipedia, 203,736 passages from a random subset of English Wikipedia;
- Toronto BookCorpus, 198,085 sentences sampled from online novels.

Together they hold 624,712 sentences. Each sentence is an input to the model on its own, and the corpus a sentence belongs to is the variable that the analysis varies.

```quote
To test the extent of the illusion, we base our experiments on four different text corpora. [...] Quora Question Pairs (QQP): QQP contains questions from the question-answering website Quora, with 164,246 datapoints. [...] Question-answering Natural Language Inference (QNLI): QNLI contains passages from Wikipedia, with 58,645 datapoints. [...] Wikipedia (Wiki): Wiki contains a random subset of English Wikipedia as prepared in (Devlin et al., 2018), 203,736 datapoints. [...] Toronto BookCorpus (Books): Books contains sentences from online novels. We sampled 198,085 sentences from the original data set.
```

## Remarks

- The corpora are four named datasets, each of which a second paper can use on its own; the note collects them because the finding that cites it is about the difference between them.
- The numbers are those of the source. The source calls the QNLI corpus "Question-answering Natural Language Inference" and the fourth corpus "Toronto BookCorpus".
