---
type: paper
title: "Spectral Indistinguishability and Learning-Curve Identifiability in Quadratic Networks"
authors: [Dekun Yang]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.20678"
summary: "Networks of units that square their input can agree in every spectral summary of the task and still learn differently, while one exact loss curve on Gaussian inputs determines their whole state up to signs."
review: draft
---

## What it shows

The model is $f_W(x)=\langle WW^\top,A(x)\rangle$, a sum of squared units with output weights that are fixed at one, trained by gradient flow on a population squared loss with a teacher of the same form. Its state is the matrix $M=WW^\top$.

- Two input densities can agree in the spectral measures that are anchored in the teacher and still give different loss curves (Theorem 3.1 and Proposition 3.2).
- For Gaussian inputs and a teacher whose eigenvalues are linearly independent over the rational numbers, two starts have the same loss at all late times exactly if their states agree up to a conjugation with a diagonal matrix of signs (Theorem 6.1).
- Locally, the values of the loss at $\frac{d(d+1)}2$ distinct times determine the state on an open dense set, and fewer values cannot have a continuous local inverse (Theorem 6.2). With an unknown teacher $d$ more values are needed (Theorem 6.5).
- With noise the difference of two loss curves can be extremely small: the number of measurements that is needed grows with a power that is twice the length of a hidden cycle (Theorem 6.7).

> [!notation]
> - $M$ — the state $WW^\top$.
> - $A(x)$ — the centred square of the input, a matrix.

## Limits

The output weights are not trained, the inputs are Gaussian and the loss is that of the population. The loss sees the whole state at once. The observations are exact.
