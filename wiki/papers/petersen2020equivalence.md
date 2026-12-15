---
type: paper
title: "Equivalence of approximation by convolutional neural networks and fully-connected networks"
authors: [Philipp Petersen, Felix Voigtlaender]
year: 2020
venue: "Proceedings of the American Mathematical Society 148 (2020), 1567-1581"
arxiv: "1809.00973"
summary: "A fully connected network approximating the first coordinate of a translation-equivariant map turns into a convolutional network of at most twice the active parameters approximating the whole map, and back: the two have equivalent rates."
review: draft
---

> [!notation]
> - $\mathcal{G}$ — the finite group of translations of the grid on which the convolutional networks act; $|\mathcal{G}|$ its size.
> - $F$ — a translation-equivariant map from a stack of input channels to a stack of output channels, determined by its first component.
> - $\varepsilon$ — the accuracy that the approximating network reaches in the $L^p$ norm over the inputs.
> - $\mathcal{C}$ — a class of measurable functions whose associated equivariant class the transference applies to.
> - $G$ — a function of the equivariant class associated to $\mathcal{C}$: a translation-equivariant map whose first component lies in $\mathcal{C}$.
> - $C$ — a constant that depends only on the size of the group, on $p$ and on the smoothness, and that the rate is equal to up to.
> - $\beta$ — the smoothness index of the first component of the target in the transferred Sobolev rate.

## What it shows

- A convolution is a translation equivariant linear map, and every convolutional network defines a translation equivariant map (Section 1.1). A translation equivariant map is determined by its first component, so approximating that component well approximates the whole map.
- Transference (Theorem 4.1): if a fully connected network of $L$ layers approximates the first component of a translation equivariant target $F$ on a group-invariant set to accuracy $\varepsilon$, then a convolutional network of the same $L$ layers and at most twice the weights approximates $F$ itself to accuracy $|\mathcal{G}|^{1/p}\,\varepsilon$ in the $L^p$ norm over inputs, for any measurable activation; the construction replaces every neuron by a whole channel carrying the value at every position (Sections 1.1 and 4.1).
- The converse (Theorem 1.1 in the image setting): a convolutional network is an affine-linear map on the flattened input, so every bound for fully connected networks transfers back, with the parameter count growing by at most $d^4$ because one convolution has as many free coefficients as the dense matrix it represents (Section 1.1).
- Consequence: all upper and lower approximation bounds established for fully connected networks translate to the same bounds, up to constants depending only on the size of the group and $p$, for the translation equivariant class whose first coordinate belongs to the original class (Section 4.2). As an example, the Sobolev rate $\varepsilon^{-C_0|\mathcal{G}|/\beta}$ of a fully connected network for targets of smoothness $\beta$ transfers to a convolutional network with ReLU, with the exponent of the usual form "input dimension over smoothness" (Proposition 4.3).
- The paper also recovers the universal approximation theorem for convolutional networks of Yarotsky as a corollary of the transference (Section 4.2, closing remark).

## Limits

- The results are for periodic (circular) convolutions on a finite group without pooling and without zero padding; the paper says both techniques destroy translation equivariance and restricts itself to the equivariant case for that reason (Section 1.3). A map that is not translation equivariant is out of reach of these networks at any size.
- The bounds are up to multiplicative constants that depend on the size of the group and on $p$: the statement is an equivalence of rates, not of constants. The optimality of the transferred rate is stated only under an encodability assumption on the weights that the paper does not state in detail, and then only up to a factor logarithmic in $1/\varepsilon$ (Remark after Proposition 4.3).
- The theorem's target is one function class at a time and the approximation is on group-invariant measurable sets; the paper gives no sample-complexity or learning statement.
- The convolutional network of Definition 3.4 mixes channels affinely after the convolution step, which the paper counts among its parameters; the paper's count of active parameters of a fully connected network is the number of non-zero entries of its matrices (Section 1.1).
- The version read is the arXiv preprint of January 2021 (arXiv:1809.00973, latest version 2021-01-28); the published version is Proceedings of the American Mathematical Society 148 (2020) 1567-1581, DOI 10.1090/proc/14789.
