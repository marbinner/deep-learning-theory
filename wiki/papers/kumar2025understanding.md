---
type: paper
title: "Towards Understanding Gradient Flow Dynamics of Homogeneous Neural Networks Beyond the Origin"
authors: ["Akshay Kumar", "Jarvis Haupt"]
year: 2025
venue: "Journal of Machine Learning Research, 26(269):1-83"
arxiv: "2502.15952"
summary: "Proves that a homogeneous network that starts small leaves the origin along the path of a start in the direction it aligned with, gives the time this takes, and shows that the sparsity of its weights lasts to the next saddle."
review: draft
---

## What it shows

The network is homogeneous of order $q\ge2$ in its weights, with a locally Lipschitz gradient. It is trained by gradient flow on a smooth convex loss from the start $\delta w_0$, with a fixed direction $w_0$ and a small scale $\delta$. The *neural correlation function* of a set of weights is the sum over the examples of the output times the negative slope of the loss at output zero.

- **Lemma 3**, taken from earlier work of the authors: the weights keep a norm of order $\delta$ up to a time $T/\delta^{q-2}$, and by then they point nearly in the direction of a point $w_\star$ of the unit sphere that is critical for the correlation function there and has a value of at least zero. The constant $T$ depends on the accuracy asked for and not on $\delta$. The lemma holds if the gradient flow of the correlation function from $w_0$ tends to $w_\star$ in direction.
- **Theorem 10**, for $q>2$: let $c>0$ be the value of the correlation function at $w_\star$, and let $w_\star$ be a strict local maximum in the second-order sense. A start exactly in the direction $w_\star$ leaves the origin at the time $\delta^{-(q-2)}/(q(q-2)c)$ up to $O(1)$, and its path, with time counted from there, has a limit as $\delta\to0$. A start in the direction $w_0$ follows the same limit path, with an error that is a power of $\delta$, over any fixed stretch of time around its own escape. That escape also comes after a time of the order $\delta^{-(q-2)}$.
- **Theorem 4** is the case $q=2$, where the time is $\frac{1}{2c}\log\frac1\delta+O(1)$.
- If the limit path converges to a saddle, the network comes close to that saddle (Corollaries 5 and 11). In feed-forward networks the rows and columns of weights that are zero at $w_\star$ stay small until then (Theorem 18 and the text after it, for linear networks and for powers above one of ReLU and leaky ReLU).

> [!notation]
> - $q$ — the order of homogeneity of the network in its weights (`L` in the paper).
> - $\delta$ — the scale of the start.
> - $w_0$ — the direction of the start. $w_\star$ is the direction in which the small weights align.
> - $T$ — a constant that does not depend on $\delta$.
> - $c$ — the value of the neural correlation function at $w_\star$.

## Limits

- ReLU networks are excluded, because their gradient is not locally Lipschitz. Experiments suggest that some of the findings hold for them (Section 4.1).
- There is no weight decay or other penalty in the loss.
- The results reach up to the first saddle after the origin and not beyond it. They do not cover starts that align with a direction of zero correlation, or with a critical point that is not a strict local maximum (Remark 13).
- The numbers are those of the journal version and of the PDF files on arXiv. The HTML version on arXiv counts an example as well, and there Theorem 10 is Theorem 11.
