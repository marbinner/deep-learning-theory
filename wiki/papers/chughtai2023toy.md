---
type: paper
title: "A Toy Model of Universality: Reverse Engineering How Networks Learn Group Operations"
authors: [Bilal Chughtai, Lawrence Chan, Neel Nanda]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning (ICML 2023), PMLR 202:6243-6267"
arxiv: "2302.03025"
summary: Reverse-engineers how small MLPs and transformers implement group composition, finds that all of them use a representation-theoretic algorithm, and that the specific representations they learn differ across seeds.
review: draft
---

## What it shows

- Describes group composition via representations (GCR), an algorithm that maps the two group elements to representation matrices, multiplies them, and scores each candidate answer by the character of the product with the inverse of the candidate (Section 4).
- Trains one-hidden-layer MLPs and transformers on composition in seven finite groups, four seeds each, and finds that every model implements the GCR algorithm: the embeddings and unembeddings are explained by a few key irreducible representations, the MLP activations contain the product representation, and restricting or excluding those terms leaves performance intact or damaged as the algorithm predicts (Section 6 and Table 3).
- Finds that the specific irreducible representations a network uses differ between seeds, as does the number of representations and the order in which they are learned; the 6-dimensional representation of the symmetric group on five elements is never learned in 50 seeds of the MLP architecture (Section 6 and Figures 7 and 8).
- Distinguishes weak universality — there are underlying principles, but any model implements them in a somewhat arbitrary way — from strong universality — the same features and circuits arise in all models trained in similar ways — and reports evidence for the first and against the second (Sections 1 and 6).

## Limits

The task is group composition, a synthetic algorithmic task, and the models are small, with one hidden layer or a small transformer; the paper does not test whether the conclusions carry to larger models that perform practical tasks. The interpretation rests on the GCR algorithm that the authors construct and on progress measures, not on a proof that no other algorithm fits the weights; the evidence for the algorithm is the fraction of variance explained, restricted and excluded losses, and manual inspection.