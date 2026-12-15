---
type: paper
title: "LEACE: Perfect linear concept erasure in closed form"
authors: [Nora Belrose, David Schneider-Joseph, Shauli Ravfogel, Ryan Cotterell, Edward Raff, Stella Biderman]
year: 2023
venue: "arXiv preprint"
arxiv: "2306.03819"
summary: "A closed-form affine erasure function, LEACE, that removes all linearly available information about a concept while minimizing the expected squared edit, together with concept scrubbing across every layer of a language model."
review: draft
---

## What it shows

- Defines linear guardedness of a representation with respect to one-hot concept labels and proves that it is equivalent to equality of class-conditional means, to zero cross-covariance between the representation and the labels, and to the optimality of the best constant predictor against every convex loss (Theorems 3.1, 3.3 and 3.4).
- Derives LEACE: among affine transformations whose output is linearly guarded, its closed-form de-meaning and whitening formula minimizes the expected squared edit distance under every positive semi-definite inner product, and is unique away from zero-variance directions of the representation and zero-weighted directions of the inner product (Theorems 4.2 and 4.3).
- Introduces concept scrubbing, applying LEACE sequentially from the first layer to the last, and reports on Pythia and LLaMA models that erasing linearly available part-of-speech information raises perplexity substantially while erasing a random subspace has little effect (Section 6, Table 1).
- Reports on BERT embeddings of biographies that LEACE reduces gender prediction accuracy to random chance with a smaller edit than INLP or RLACE, and that the downstream profession classifier keeps most of its accuracy while its gender true-positive-rate gap drops (Section 5 and Figure 2).

## Limits

The guarantee is only against linear predictors of the concept: the paper says nonlinear adversaries are not covered and conjectures that nondestructively preventing a general nonlinear adversary is intractable without detailed knowledge of the data-generating process (Section 7). The experiments target the concepts of gender and part-of-speech on embeddings of English text, and the authors call for tests on narrower concepts and behavioral outcomes. LEACE uses an oblique projection whose singular values can exceed one, so the source adds a trace-preserving convex combination with an orthogonal projection in early scrubbing experiments (Appendix H).
