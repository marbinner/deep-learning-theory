---
type: paper
title: "A Minimalist Example of Edge-of-Stability and Progressive Sharpening"
authors: [Liming Liu, Zixuan Zhang, Simon Du, Tuo Zhao]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2503.02809"
doi: 10.48550/arXiv.2503.02809
summary: Proves progressive sharpening and self-stabilization along the whole gradient descent trajectory for a width-one two-layer linear network with a two-dimensional Gaussian input.
review: draft
---

## What it shows

- A two-layer width-one linear network on a two-dimensional Gaussian input, one feature relevant to the response and one irrelevant feature of larger scale, is trained on the population squared loss by gradient descent with a clipped update on the irrelevant coordinate.
- For a step size in a stated range and an initialization in an explicit set, the paper proves one progressive-sharpening phase in which the sharpness rises and exceeds $2/\eta$ and one self-stabilization phase in which it falls back, and demonstrates empirically that the two alternate during the edge of stability (Figure 1).
- The paper proves that the loss converges and that the sharpness is ultimately bounded by a value arbitrarily close to $2/\eta$ from above.
- The paper proves a non-asymptotic decay rate for the part of the loss that depends on the relevant direction, and shows that the gradient flow solution has a larger sharpness than the gradient descent trajectory.

## Limits

- The proof is for one width-one two-layer linear network, a population loss and a Gaussian input with a two-dimensional covariance; the paper presents it as a minimalist example and not as a statement about practical architectures.
- The update clips one coordinate, and the initialization and step size range are those the paper states; the analysis does not cover an arbitrary initialization or an arbitrary step size.
- The paper's experiments on a two-layer network on CIFAR-10 illustrate a trade-off in the step size; they do not verify the theorem outside its stated setting.
