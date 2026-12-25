---
type: paper
title: "Probability-Signature Dynamics: Unpacking Modular Addition Learning Within Two-Layer Networks"
authors: ["Yunji Wang", "Junjie Yao", "Linyu Liu", "Pinyan Lu", "Zhi-Qin John Xu"]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.11833"
summary: "Derives the leading gradient terms of a small two-layer network on modular addition from statistics of the data; they split into one small system for each Fourier frequency, and weight decay sets a threshold for which frequencies grow."
review: draft
---

## What it shows

- Near a small start, and for an activation that is smooth at zero, the gradient flow of a two-layer network with one-hot inputs and the cross-entropy loss is given to leading order by conditional statistics of the training distribution, the *probability signatures* (Proposition 1, Theorem 1).
- On the full table of modular addition the Fourier transform makes these operators diagonal. For each hidden unit and each nonzero frequency the leading terms are a system of three complex amplitudes, in which each amplitude is driven by the product of the other two and shrunk by weight decay (Section 4.1).
- **Weight decay is a change of time in this system** (Appendix E.4). Take out the factor $\mathrm{e}^{-\lambda t}$ from the three amplitudes and measure time by the clock $s=\frac{C}{\lambda}(1-\mathrm{e}^{-\lambda t})$. What remains is the system without weight decay. If that system blows up at $s^\star<C/\lambda$, the one with weight decay blows up at the time $-\frac1\lambda\log\bigl(1-\lambda s^\star/C\bigr)$.
- **Proposition 2**: among the frequencies of one unit, the one with the smallest $s^\star$ blows up first if $s^\star<C/\lambda$, and becomes the dominant frequency of the unit. The phases of its three amplitudes align on the way. The authors read $C/\lambda$ as a survival threshold that is the same for all units, while $s^\star$ depends on the initial weights.
- Uniformly random labels can make the loss fall faster at the very start than the labels of modular addition, because more examples share a label and one of the two inputs (Theorem 3).

> [!notation]
> - $C$ — the positive factor in front of the products in the system of one frequency.
> - $s$ — the clock that takes the place of time. $s^\star$ is its value at which the system without weight decay blows up.

## Limits

- The change of time and Proposition 2 are about the truncated leading-order system, and the blow-up is that of the truncated system. The authors do not claim that the approximation holds through the whole of training (Section 7).
- The proposition is stated for $s^\star<C/\lambda$. That a frequency with a larger $s^\star$ does not grow is said in the text after it. It follows because the clock never reaches $C/\lambda$.
- Proposition 2 is for the full table without noise. For a sample of it with noisy labels the paper bounds the variance of the deviation from the leading terms (Theorem 2).
- The products come from the second derivative of the activation at zero. It must not be zero, which excludes linear and tanh networks (Theorem 1, Appendix B). The experiments of the main text use GELU.
