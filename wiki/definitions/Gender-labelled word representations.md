---
type: definition
kind: object
summary: Static GloVe word vectors and contextual BERT sentence representations paired with binary labels for whether a word is male-biased or female-biased.
axis: [data, target]
source: "[[ravfogel2020null]]"
locator: "Sections 6.1 and 6.3"
review: draft
---

**Gender-labelled word representations** are static GloVe word vectors paired with binary labels indicating whether a word is male-biased or female-biased, and BERT `[CLS]` representations of biographies paired with gender labels, the two representation sets on which [[ravfogel2020null]] evaluates gender-neutralizing projections.

```quote
Our debiasing targets are the uncased version of GloVe word embeddings (Zhao et al., 2018), after limiting the vocabulary to the 150,000 most common words. [...] In BERT representation, we represent each biography as the last hidden state of BERT over the $CLS$ token.
```

## Remarks

- The source describes the GloVe data as the Ravfogel et al. (2020) dataset of word representations coupled with binary labels indicating male-biased or female-biased words, normalized to unit norm ([[ravfogel2022kernelized]], Section 4); the biographies are the Bias-in-Bios corpus of De-Arteaga et al. (2019).
- The labels record a binary gender association; [[ravfogel2022kernelized]] notes that gender is not binary as a limitation.
