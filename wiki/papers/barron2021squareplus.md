---
type: paper
title: "Squareplus: A Softplus-Like Algebraic Rectifier"
authors: [Jonathan T. Barron]
year: 2021
venue: "arXiv preprint"
arxiv: "2112.11687"
summary: Introduces squareplus, an activation that resembles softplus but is computed with only algebraic operations, and compares its speed on a CPU and a GPU with softplus and the rectifier.
review: draft
---

## What it shows

- Defines the softplus as $\log(\exp(x)+1)$ and states that it is an upper bound on the rectifier $\max(x,0)$ that approaches it when $|x|$ is large, and that unlike the rectifier it is infinitely differentiable (Eq. (2) and the text around it).
- Notes that the derivative of the softplus is the logistic sigmoid and that its second derivative is the density of a logistic distribution, and that a naive implementation of the softplus is numerically unstable when $x$ is large, so most implementations return $x$ there (the text after Eq. (2) for the numerical instability, and the text after Eq. (5) for the two derivatives).
- Introduces **squareplus**, the function $\frac{1}{2}\left(x+\sqrt{x^2+\beta}\right)$ of its input for a hyperparameter $\beta\geq 0$, which is non-negative, infinitely differentiable, an upper bound on the rectifier that approaches it as $|x|$ grows, and is computed with addition, multiplication and a square root alone (Eq. (3)).
- Reports that on a CPU squareplus is about six times faster than the softplus and comparable to the rectifier, and on a GPU about $10\%$ faster than the softplus, which it attributes to memory bandwidth rather than computation (Table 1 and the text after it).

## Limits

- The paper reports timings on one CPU and one GPU, for one million and one hundred million inputs with JAX, and no training experiments: it gives no evidence about the accuracy or the training dynamics of either activation.
- The softplus is the baseline that the paper proposes to replace, not its subject; the definition is given in one equation and the properties are stated without proof.
- The paper's reference [5] for the softplus is Dugas, Bengio, Bélisle, Nadeau and Garcia, "Incorporating second-order functional knowledge for better option pricing", NIPS 2000.

> [!notation]
> - $\beta$ — the hyperparameter of squareplus that sets the size of the curved region near the origin; the source writes `b`.
