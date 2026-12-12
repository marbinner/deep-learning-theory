---
type: paper
title: "Rethinking Attention with Performers"
authors: [Krzysztof Choromanski, Valerii Likhosherstov, David Dohan, Xingyou Song, Andreea Gane, Tamas Sarlos, Peter Hawkins, Jared Davis, Afroz Mohiuddin, Lukasz Kaiser, David Belanger, Lucy Colwell, Adrian Weller]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2009.14794"
summary: Introduces the Performer, a transformer whose attention is computed from positive orthogonal random features that estimate the softmax kernel, with linear space and time in the sequence length and guarantees on the approximation.
review: draft
---

## What it shows

- Approximates the softmax attention kernel, the exponential of the inner product of a query and a key, by an unbiased estimator built from random projections of the two vectors, drawn from an isotropic distribution and made orthogonal by the Gram-Schmidt procedure, together with the exponential factor that keeps every feature positive (Lemma 1 and Section 2.4).
- Computes the attention of a sequence without forming the attention matrix of its pairs: the feature matrices are multiplied by the values first, so that the layer costs time and space linear in the length of the sequence, against a quadratic cost for the exact attention (Section 2.2, Eq. 4, and Appendix B.3); the unidirectional case uses prefix sums (Appendix B.1).
- Shows that with trigonometric random features the mean squared error of the estimate diverges as the kernel value tends to $0$, while with positive features it tends to $0$ (Lemma 2), and that the renormalizer of the attention weights can then be negative, which the source reports prevents the training or gives a sub-optimal model (Section 2.3).
- Bounds the entries of the estimated attention matrix for the trigonometric mechanism with orthogonal features: with a number of projections that depends on the dimension of the queries and the keys and on the radius of the ball they live in, and not on the length of the sequence, every entry is within a given error of the exact one, with constant probability (Theorem 4); the bound is not proved for the positive features of the layer.
- Shows that orthogonal features lower the mean squared error of the estimate by an explicit amount, for every dimension of the queries and the keys, and give tail bounds that are exponentially smaller than those of independent features (Theorems 2 and 3).
- Shows that the regularized softmax kernel, whose projections are drawn on the sphere of radius $\sqrt{d}$, is a lower bound of the softmax kernel entry by entry, and is within a factor that tends to one of it from below as the dimension grows, under a bound on the infinity norm of the attention matrix (Theorem 1).
- Reports on TrEMBL protein modelling and PG-19 that a Performer reaches close to the accuracy of the exact-softmax transformer, and on ImageNet64 that it matches the Reformer at a length where regular Transformers are unfeasible, with nearly linear time in the sequence length, and that positive features redrawn periodically are needed to match the transformer on PG-19, where the trigonometric ones are unstable (Section 4).

## Limits

The guarantees are on the estimator of the attention matrix at fixed queries and keys, not on what a trained transformer computes: the source says that a tight approximation of the attention can still have its errors amplified across the layers of the model (Section 4.3). The approximation is of the softmax kernel up to the $1/\sqrt{d}$ scaling of the dot products, which the queries and the keys absorb, and which the paper writes without (Section 2.3). The experiments are on protein sequences, images and [[One Billion Word Benchmark|one billion-word]] language modelling, and compare with the sparse and low-rank attention of the time; the paper does not study what the trained layer represents.
