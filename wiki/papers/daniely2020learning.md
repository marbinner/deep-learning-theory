---
type: paper
title: "Learning Parities with Neural Networks"
authors: [Amit Daniely, Eran Malach]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2002.07400"
summary: Shows that sparse parities of a planted set of bits are learnable by gradient descent on a depth-two network under a distribution that correlates the planted bits with the label, while linear methods on bounded embeddings fail.
review: draft
---

## What it shows

Let $n$ be the number of input bits and $A$ the planted set of $k$ bits, for some odd $k \ge 3$, whose parity is the label, under the hinge loss.

- Constructs a family of distributions over $\{\pm 1/\sqrt{n}\}^n \times \{\pm 1\}$: half the mass is uniform on the cube, and half comes from the distribution that puts the bits outside the planted set uniform and independent and the bits in $A$ each $+1$ or $-1$ with probability $1/2$, with the label the parity of the bits in $A$ (Section 2).

> [!notation]
> - $A$ — the planted set of bits whose parity is the label.

- Proves a lower bound for linear methods: for any embedding into $[-1,1]^N$ and any bound $B$ on the norm of the readout weights, if $k \le n/16$ there is a distribution in the family on which every such linear classifier has loss at least $1/2 - \sqrt{N} B / 2^k \sqrt{2}$ (Theorem 1).

> [!notation]
> - $N$ — the dimension of the embedding of the linear method. Here $N$ is an embedding dimension, not a width.

- Proves an upper bound for gradient descent: a depth-two ReLU6 network of $2q$ neurons, trained by gradient descent on the population loss with an explicit $\ell_2$ penalty and a symmetric initialization, with step sizes and penalties $\eta_1 = 1$, $\lambda_1 = \frac{1}{2}$ and $\eta_t = \frac{k^2}{T\sqrt{q}}$, $\lambda_t \le \frac{k}{n}$ for every step $t > 1$, has, with probability $1-\delta$ over the initialization, a step $t \le T$ at which both its error and its loss are at most $O(k^{10}/q + k^8/\sqrt{q} + qk/\sqrt{n} + k^2\sqrt{q}/T)$, for $q \ge \Omega(k^7 \log(k/\delta))$ and $7 \le k \le O(n^{1/10})$ (Theorem 2).

> [!notation]
> - $q$ — half the number of neurons of the network.
> - $T$ — the number of gradient-descent steps of the statement.
> - $\delta$ — the failure probability over the initialization.

- The proof shows the mechanism: after the first gradient step a subset of first-layer neurons implements the parity features, because the bits outside the planted set have zero correlation with the label and the bits inside have large correlation; the rest of the training keeps those weights close (Section 5).

## Limits

- The data distribution is constructed so that the planted bits correlate with the label: half the mass is uniform on the cube, where the parity has no correlation with any single bit, and the other half sits outside the planted set, where the planted bits are fair and carry the signal (Section 2). The separation is therefore a statement about this family of constructed distributions, not about isotropic data.
- The upper bound trains on the population loss, with an explicit weight penalty and a symmetric initialization; the network is a depth-two ReLU6 network whose width must grow as a power of $k$.
- The separation is exponential in $k$ against linear methods on any fixed embedding: the family cannot be approximated by any polynomial-size linear method, and it can be trained to by gradient descent, the two theorems being the two directions of one separation about the same constructed family. The paper's discussion claims more than this: it says the result shows neural networks are "a strictly stronger learning model than any linear model, including linear classifiers, kernel methods and random features", which the theorems do not cover beyond linear separators over a fixed embedding of bounded norm.
