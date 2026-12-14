---
type: paper
title: "Neural Collapse for Unconstrained Feature Model under Cross-entropy Loss with Imbalanced Data"
authors: [Wanli Hong, Shuyang Ling]
year: 2024
venue: "Journal of Machine Learning Research 25(192), 1–48"
arxiv: "2309.09725"
summary: Characterizes the class means at a regularized cross-entropy optimum with unequal class sizes and gives a finite threshold for minority predictions to coincide.
review: draft
---

## What it shows

- Theorem 2 describes the global solution in the unconstrained features model. Examples in a class share a feature vector. The mean predictions have a block structure determined by the class sizes.
- For two class sizes, Theorem 3 and Corollary 4 give a threshold at which the mean predictions of all minority classes coincide. The threshold depends on the penalty and on the number of samples in a minority class.
- Section 4 compares the predictions with measurements on trained networks.

## Limits

The optimization treats the last-layer features as free variables. The threshold concerns the training data at a global optimum of this model. It gives no test error or time at which training reaches the optimum.

The theorem numbers above refer to the journal version. Its Corollary 4 is Corollary 3.3 in the arXiv version.
