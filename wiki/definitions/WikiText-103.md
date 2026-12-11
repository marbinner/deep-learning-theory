---
type: definition
kind: object
family: dataset
axis: [data, target]
summary: WikiText-103 is a corpus of about 103 million tokens of English Wikipedia used to train and evaluate language models.
source: "[[press2022train]]"
locator: "Section 2.1, Experiment Setup"
review: draft
---

**WikiText-103** is a corpus of English text from Wikipedia, about 103 million tokens or half a gigabyte, used by [[press2022train]] to train and evaluate transformer language models. A model trained on it is evaluated on its validation set at input lengths that need not equal the length of the subsequences it was trained on.

```quote
We first test the extrapolation abilities of various position methods on the WikiText-103 corpus (Merity et al., 2016) using the transformer language model of Baevski & Auli (2018). [...] The training set is about 103 million tokens from English Wikipedia (half a gigabyte).
```

## Remarks

- The corpus fixes the distribution of the inputs and the target together: the task is to predict the next token of English Wikipedia text. The loss is that of [[autoregressive next-token prediction]].
- The paper also reports runs on the Toronto BookCorpus and on a 461 GB combination of the RoBERTa corpus and English CC-100, against the sinusoidal baseline only; this note is the corpus of the small runs only.
