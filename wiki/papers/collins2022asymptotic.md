---
type: paper
title: "Asymptotic Freeness of Layerwise Jacobians Caused by Invariance of Multilayer Perceptron: The Haar Orthogonal Case"
authors: [Benoît Collins, Tomohiro Hayase]
year: 2022
venue: "Communications in Mathematical Physics 397, 85-109"
arxiv: "2103.13466"
doi: "10.1007/s00220-022-04441-7"
summary: Proves asymptotic freeness of the layerwise activation Jacobians and weight matrices of a multilayer perceptron with independent Haar orthogonal weights, and derives the S-transform product formula.
review: draft
---

> [!notation]
> - $N$ — the common width of the layers of the network, sent to infinity.
> - $J^{(l)}$ — the layerwise input-output Jacobian of the first $l$ layers of the network.
> - $D^{(l)}$ — the diagonal matrix of the activation derivative at layer $l$, the derivative of the nonlinearity applied entrywise at the layer's pre-activations.

## What it shows

- The setting is a fully connected multilayer perceptron of depth $L$ with $N$ units per layer, each weight matrix drawn independently from the Haar measure on the orthogonal group, scaled by a deterministic constant, with the input and the weights independent, and with the biases set to zero; the paper announces the distribution conditions "(d1), …, (d4)" and the activation conditions "(a1), …, (a5)" of Section 2.1 — (d1) bounds the norm of the input, (d2) gives the weight scales, (d3) the independence of the family $(x^{0},W_{1},\dots,W_{L})$ — and the analysis is in the limit $N \to \infty$ at fixed depth.
- The main theorem (Theorem 4.1): if the tuple of activation Jacobians $(D^{(1)}, \dots, D^{(L)})$ has a limit joint distribution almost surely, then the tuples of weight matrices and their transposes and the tuple of activation Jacobians are almost surely [[Asymptotic freeness|asymptotically free]] as $N \to \infty$; two further propositions (Propositions 4.2 and 4.3) drop the assumption on the limit joint distribution of $(D^{(l)})$ for the cases needed by dynamical isometry and by the Fisher information.
- Corollary 5.1: the [[S-transform]] of the layerwise Jacobian product $J^{(l)} (J^{(l)})^\top$, the matrix whose singular values are the isometry of one layer's signal, is the product of the S-transforms of the squared activation derivatives, times the product of the inverse weight scales, in the limit, which the paper states is a resolution of an unproven result in its reference [18], Pennington, Schoenholz and Ganguli, "The emergence of spectral universality in deep networks" (AISTATS 2018), which this wiki has no paper note for.
- The recursion for the limit spectral distributions of the layerwise quantities, Eqs. (5.15)-(5.16), is derived in Section 5.1 by the same freeness; Section 5.2 extends the analysis to the Fisher information matrix of the network (Eqs. (5.4)-(5.12)), with its conditional Fisher information built from the same recursive quantities.

## Limits

- The weights are Haar orthogonal; the proof uses the unitary invariance of the Haar measure and the freeness of independent Haar unitaries. The proof relies on the orthogonal invariance of the weight matrices: the paper states that it therefore "covers and generalizes the GOE case" (Section 6), and that asymptotic freeness for Gaussian initialization is also treated in its references [6, 29, 30, 16] (Section 1.2); the paper expects the principal results to extend to orthogonal/unitary/permutation-invariant weights (Section 6).
- The result is asymptotic in the width $N$ at fixed depth $L$; no finite-width or joint depth-width statement is given.
- The first version of the main theorem assumes the existence of the limit joint distribution of $(D^{(l)})$; the versions that drop it (Propositions 4.2, 4.3) are the ones applied to dynamical isometry and Fisher information.