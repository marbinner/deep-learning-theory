---
type: paper
title: "SPEAR: Exact Gradient Inversion of Batches in Federated Learning"
authors: [Dimitar I. Dimitrov, Maximilian Baader, Mark Niklas Müller, Martin Vechev]
year: 2024
venue: "arXiv preprint"
arxiv: "2403.03945"
summary: "Shows that the inputs of a whole batch can be computed exactly from the gradient of a linear layer that is followed by the ReLU, because the derivatives at silent units are zero."
review: draft
---

## What it shows

- **The gradient has a low rank** (Theorem 3.1). For a layer $Z=WX+b$ with a batch of $B$ inputs (the paper writes `b` for their number) as the columns of $X$, the gradient of the loss in $W$ is the product of the matrix $\partial\mathcal{L}/\partial Z$ and $X^\top$. So its rank is at most $B$.
- **One unknown matrix is left** (Theorem 3.2). If both factors have full rank and $B$ is at most the number of inputs and of units, any factorization of the gradient with the inner size $B$ gives the inputs and the derivatives up to one invertible matrix $Q$ of the size $B\times B$.
- **Silent units determine it** (Theorem 3.3). Behind the layer comes the ReLU, so the derivative at a unit is zero for each example on which it is silent. If there are $B-1$ units that are all silent on the example $i$, and the derivatives of the other examples are linearly independent on them, the column $i$ of $Q$ follows up to a factor from the rows of the factorization that belong to these units. The factors follow from the gradient of the bias (Theorem 3.5).
- From this the paper makes an algorithm that recovers batches of up to about $25$ images exactly from the gradient of a fully connected network, as the abstract says.

## Limits

- The statements are about one gradient, and not about a run of training.
- What is said here was read in version 3 on arXiv, of December 2024: the abstract and Sections 1 to 3. The algorithm and the experiments were not read for this note.

> [!notation]
> - $Z$ — the inputs of the units for all examples of the batch, one column for each example.
> - $Q$ — the unknown invertible matrix between two factorizations of the gradient.
