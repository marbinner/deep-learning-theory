---
type: paper
title: "Limitations of the Lipschitz constant as a defense against adversarial examples"
authors: [Todd Huster, Cho-Yu Jason Chiang, Ritu Chadha]
year: 2019
venue: "ECML PKDD 2018 Workshops, Lecture Notes in Computer Science, Springer, 2019, pp. 16-29"
arxiv: "1807.09705"
doi: "10.1007/978-3-030-13453-2_2"
summary: Shows that the atomic Lipschitz bound limits the intrinsic variability of the slope of a ReLU network along every line, and analyzes the theoretical and practical limitations of Lipschitz-based adversarial robustness certificates.
review: draft
---

> [!notation]
> - $c$ — the separation between opposite-class inputs in Proposition 1.

## What it shows

- A Lipschitz constant can in principle certify robustness: for a dataset whose opposite-class inputs are separated by more than $c$ in the $L_p$ norm, there exists a $2/c$-Lipschitz function that classifies every training point correctly against perturbations of $L_p$ norm less than $c/2$ (Proposition 1). The paper notes that this does not say such a function is easy to learn from examples or generalizes to new ones (Section 2).
- For a network of $n\ge 2$ affine layers interleaved with ReLU activations in the $L_\infty$ class of Definition 2, the atomic bound is the product $\prod_i \lVert W_i\rVert_\infty$ of the induced infinity norms of its weight matrices, and membership requires this product to be at most $k$ (Definition 2 and Eq. (7)); in particular the absolute value is representable with bound $2$ but not with bound $1$ (Eq. (8)).
- The intrinsic variability of a function on the real line is its total variation over the real line plus the absolute values of its limits at $\pm\infty$ (Definitions 3 and 4). For any network $f$ with atomic $L_\infty$ bound $k$, and any line $x\mapsto W_0 x+b_0$ with $\lVert W_0\rVert_\infty=1$, the intrinsic variability of the derivative of the restriction of $f$ to the line is at most $2k$ (Theorem 4.1). Since the slope of the absolute value has intrinsic variability $4$, the absolute value requires $k\ge 2$ (Section 4.2).
- The paper reports experiments showing that penalties on the atomic bound trade off certified robustness against accuracy on unperturbed data, and argues that paired-layer bounds improve expressiveness but still degrade for oscillating functions (Sections 4.1, 5 and 6).

## Limits

- The theoretical limitation of Theorem 4.1 is specific to the atomic $L_\infty$ product bound; because $\lVert W\rVert_2\le \lVert W\rVert_\infty$ the paper says it also limits the $L_2$ atomic class, but it does not rule out other ways of constraining the Lipschitz constant such as the paired-layer method.
- The robustness of Proposition 1 is an existence statement about a function built from the data; the paper itself says the constructed function is likely to generalize poorly and does not address how to learn it.
- The experiments are on MNIST, with a two-layer fully connected network in Section 4.1 and the paired-layer comparison of Section 5; they are not a theorem about all Lipschitz-constrained networks.
