---
type: paper
title: "Universal Approximation Property of Fully Convolutional Neural Networks with Zero Padding"
authors: [Geonho Hwang, Myungjoo Kang]
year: 2026
venue: "Applied and Computational Harmonic Analysis, volume 82, article 101833 (February 2026), the journal of the DOI below; the arXiv version of the paper names the journal Neural Networks"
arxiv: "2211.09983"
doi: "10.1016/j.acha.2025.101833"
summary: "Proves that fully convolutional networks with zero padding approximate every continuous function on a compact set of tensors, and gives the minimum depth for a kernel of size three."
review: draft
---

## What it shows

> [!notation]
> - $c$ — the number of channels of the input of a fully convolutional network, $c'$ that of its output, and $c_l$ the number of channels of hidden layer $l$.
> - $N_{\mathrm{d}}$ — the minimum number of convolutional layers of a shallow, wide network with kernel size three that approximates every continuous function on a compact set, as a function of the spatial dimension $d$.

- A fully convolutional network with zero padding — a composition of zero-padding convolutional layers and one pointwise activation, mapping $c$ channels over $d$ spatial positions to $c'$ channels over the same $d$ positions — has the universal approximation property in the space of continuous functions on a compact set, uniformly (Sections 4.3 and 4.4).
- For a kernel size of three and a non-polynomial continuous activation, the minimum depth $N_{\mathrm{d}}$ of a shallow, wide network that has the property is $2$ for $d = 1, 2$, $3$ for $d = 3$ and $d - 1$ for $d \ge 4$, and one layer fewer does not suffice on some compact set (Theorem 1, from Propositions 4, 5 and Lemma 11).
- A deep, narrow network of at most $c_1 + c_2 + 2$ channels per hidden layer has the property for every kernel size of at least three and every non-affine continuous activation with a point where its derivative does not vanish (Theorem 2, Condition 1): the width bound does not grow with the spatial dimension.
- The property comes from zero padding, which breaks translation equivariance: the paper says that translation equivariance conflicts with the universal approximation property for tensor-to-tensor functions, that zero padding is a padding method that disrupts it, and that the asymmetry originating from the boundary propagates toward the centre and thereby makes the property achievable (Remark 10). With cyclic padding a shallow network keeps the equivariance and cannot approximate an arbitrary tensor-to-tensor function (Proposition 4).
- The results cover every spatial dimension, with Section 5 mirroring the one-dimensional proofs for several spatial axes at once, and a polynomial activation is as expressive as the non-polynomial one in the deep, narrow case, as for multilayer perceptrons.

## Limits

- The statements are about approximation on a compact set of the whole space, uniformly, and not about a network trained on a sample; the paper gives no quantitative error estimate and lists striding, dilation and pooling as open (Section 6).
- The minimum depth of Theorem 1 is stated for kernel size three; Remark 12 says the argument extends to any kernel size for which the constant function propagates fast enough from the edge to the centre, without proving it.
- Theorem 2 needs Condition 1 on the activation — a point at which the activation is continuously differentiable with a derivative that does not vanish — and its width bound counts the channels of hidden layers only.
- The proofs are given for zero padding; the paper says other padding schemes would require the same analysis modified, and treats cyclic padding only as the case in which equivariance survives.