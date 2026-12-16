---
type: definition
kind: object
summary: Uncased GloVe word vectors with gender-bias labels and biography representations with gender labels, used to evaluate gender-neutralizing projections.
axis: [data, target]
source: "[[ravfogel2020null]]"
locator: "Sections 6.1 and 6.3"
review: draft
---

In [[ravfogel2020null]], the GloVe word vectors are the uncased embeddings restricted to the 150,000 most common words and labelled in three classes — male-biased, female-biased and neutral — while the biography representations are BOW, BWV (summed FastText token vectors) and BERT `[CLS]` representations of the Bias-in-Bios corpus, paired with gender labels. [[ravfogel2022kernelized]] discards the neutral words and uses the binary male-biased or female-biased labels.

```quote
Our debiasing targets are the uncased version of GloVe word embeddings (Zhao et al., 2018), after limiting the vocabulary to the 150,000 most common words. [...] In BERT representation, we represent each biography as the last hidden state of BERT over the $CLS$ token.
```

## Remarks

- [[ravfogel2022kernelized]] describes the GloVe data as the Ravfogel et al. (2020) dataset of word representations coupled with binary labels indicating male-biased or female-biased words, normalized to unit norm (Section 4); the biographies are the Bias-in-Bios corpus of De-Arteaga et al. (2019).
- The binary labels of [[ravfogel2022kernelized]] record a binary gender association; that paper notes that gender is not binary as a limitation.
