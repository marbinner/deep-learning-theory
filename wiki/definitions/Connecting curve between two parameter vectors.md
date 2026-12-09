---
type: definition
kind: object
summary: A continuous curve in parameter space from one parameter vector to another, with the average training loss along it.
source: "[[garipov2018loss]]"
locator: "Sections 3.1 and 3.2"
about: ["[[Mode connectivity]]"]
review: draft
---

Let $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}$ be a training objective and let $\theta_1, \theta_2 \in \mathbb{R}^p$ be two parameter vectors. A **connecting curve** between them is a continuous map $\gamma : [0,1] \to \mathbb{R}^p$ with $\gamma(0) = \theta_1$ and $\gamma(1) = \theta_2$. Its average loss is

$$\bar{\mathcal{L}}(\gamma) = \int_0^1 \mathcal{L}(\gamma(s)) \, \mathrm{d}s .$$

A one-bend polygonal chain is the connecting curve

$$\gamma_\vartheta(s) = \begin{cases} 2\left(s\vartheta + \left(\frac{1}{2} - s\right)\theta_1\right), & 0 \le s \le \frac{1}{2}, \\[4pt] 2\left(\left(s - \frac{1}{2}\right)\theta_2 + (1 - s)\vartheta\right), & \frac{1}{2} < s \le 1, \end{cases}$$

where the bend $\vartheta \in \mathbb{R}^p$ is a free parameter vector. A quadratic Bezier curve is

$$\gamma_\vartheta(s) = (1-s)^2 \theta_1 + 2s(1-s)\vartheta + s^2 \theta_2 .$$

> [!notation]
> - $\gamma$ — a continuous path in parameter space, as a set of parameter vectors.
> - $s$ — the position along a curve, from 0 at one endpoint to 1 at the other.
> - $\vartheta$ — the bend of a one-bend polygonal chain: the parameter vector that the curve passes through at $s = 1/2$.

## Remarks

- The source writes the endpoint vectors as `w_1` and `w_2`, the number of weights as `|net|`, the curve as `\phi`, and its bend as `\theta`; they are $\theta_1$ and $\theta_2$, $p$, $\gamma$ and $\vartheta$ here.
- The source weights the integral by the speed of the curve, which makes it an average over a uniform distribution on the curve. The loss minimized in its experiments, and the average written here, is the unweighted integral over $s$, an average over a uniform distribution on $[0,1]$ (Section 3.1).
