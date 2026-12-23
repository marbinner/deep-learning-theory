---
type: paper
title: "Gradient Flow Equations for Deep Linear Neural Networks: A Survey from a Network Perspective"
authors: [Joel Wendin, Claudio Altafini]
year: 2026
venue: "SIAM Review 68(2), 293-345"
arxiv: "2511.10362"
doi: "10.1137/24M1715519"
summary: "Surveys how linear networks of any depth train under gradient flow on the squared loss: what is conserved, which symmetries the motion has, where it can stop and how fast it converges."
review: draft
---

## What it shows

The network is $f(x)=W^{(L)}\cdots W^{(1)}x$. It is trained by gradient flow on the squared loss. The survey writes all weight matrices as blocks of one matrix $A$, the adjacency matrix of the network. The network's function is then a block of the power $A^L$, and training is one equation for $A$ (Proposition 4).

- For every hidden layer the matrix $W^{(l)}W^{(l)\top}-W^{(l+1)\top}W^{(l+1)}$ does not change during training (Proposition 6).
- Rotating or reflecting the units of the hidden layers turns one training run into another. If two starts differ by $W^{(l)}\mapsto Q_lW^{(l)}Q_{l-1}^\top$, then the two runs differ by the same change at all times (Proposition 8). The two networks compute the same function throughout. A general invertible change of the hidden units also keeps the function of a given network, but the survey points out that it does not in general carry one run into another (Section 3.5).
- Every run stays bounded and converges to a single critical point of the loss (Proposition 12). Every local minimum is a global one, and every other critical point is a saddle (Proposition 14, from earlier work).
- The value of the loss at a critical point is half the sum of the squares of the singular values of the data that the network has not learned. With $c$ outputs there are $2^c$ such values (Proposition 15).
- Let the widths rise up to some layer and fall after it. Then the loss falls exponentially if the conserved matrices below this layer have enough positive eigenvalues and those from it on have enough negative ones (Proposition 27). A result for other widths is quoted (Proposition 28).
- Balanced starts, for which the conserved matrices are zero, stay balanced, and all layers then have the same singular values (Propositions 31 and 34). Starts whose layers only share their singular vectors do not in general keep this property (Proposition 31).

> [!notation]
> - $A$ — the adjacency matrix of the network: the weight matrices as blocks below the diagonal, and zeros elsewhere.
> - $Q_l$ — an orthogonal matrix that acts on the units of the hidden layer $l$. $Q_0$ and $Q_L$ are the identity, so inputs and outputs are not turned.
> - $c$ — the number of outputs.

## Limits

This is a survey. The authors name the form with the adjacency matrix as their own contribution, and say that the statement on rotations was pointed out in earlier work (Section 3.5). The results are for the squared loss, continuous time, data matrices of full rank with at least as many examples as inputs, and networks in which no layer is narrower than the output (Assumption 1). The count of the critical values also needs singular values of the data that are different and not zero, and whose squares have different partial sums (Assumption 2). With a finite step the conservation laws no longer hold exactly (Section 7). The authors write that it remains to be shown rigorously under what conditions a network that starts near zero learns the singular values one after another, from the largest to the smallest (Section 8). The proposition numbers are those of the arXiv version.
