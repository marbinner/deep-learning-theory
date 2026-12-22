---
type: paper
title: "Exact learning dynamics of deep linear networks with prior knowledge"
authors: [Lukas Braun, Clémentine Dominé, James E. Fitzgerald, Andrew M. Saxe]
year: 2022
venue: "Advances in Neural Information Processing Systems 35"
doi: "10.52202/068431-0479"
summary: "Solves gradient flow of a two-layer linear network on whitened inputs from balanced starts of any size, and reads the function, the representations and the tangent kernel off the solution."
review: draft
---

## What it shows

The network has two linear layers and is trained by gradient flow on the squared loss. The input covariance is the identity and the start is balanced, $W_1W_1^\top=W_2^\top W_2$.

- The matrix with the blocks $W_1^\top W_1$, $W_1^\top W_2^\top$, $W_2W_1$ and $W_2W_2^\top$ obeys a matrix Riccati equation, a result that the paper takes from Fukumizu (Eqs. 4 to 6). The paper gives a form of the solution that is stable to compute and allows unequal numbers of inputs and outputs (Section 3).
- The network function, the similarity matrices of the hidden layer and the finite-width tangent kernel are blocks of this matrix or sums of them (Eqs. 7 to 9).
- Starts with a large function can learn at an exponential rate, from the start on, and still end in the same representation as small starts (Theorem 3.2 and Section 4).
- The solution is applied to continual learning, reversal learning and the revision of structured knowledge (Section 6).

## Limits

Whitened inputs, balanced starts and conditions on ranks are needed for the solution. Two layers.
