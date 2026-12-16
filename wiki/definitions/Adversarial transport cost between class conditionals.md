---
type: definition
kind: quantity
summary: The least probability, over couplings of the two class-conditional distributions, that two coupled inputs have disjoint perturbation neighborhoods.
source: "[[bhagoji2019lower]]"
locator: "Definition 1 and Section 3.2"
review: draft
---

Let $N$ be a neighborhood map on a space $\mathcal{X}$, with $N(x)$ the nonempty set of inputs that the adversary may move $x$ to, and let $p_0,p_1$ be two probability distributions on $\mathcal{X}$. The **adversarial transport cost** between $p_0$ and $p_1$ is

$$T_N(p_0,p_1)=\inf_{\omega\in\Pi(p_0,p_1)}\mathbb{E}_{(x,x')\sim\omega}\mathbf{1}[N(x)\cap N(x')=\varnothing],$$

where $\Pi(p_0,p_1)$ is the set of couplings of $p_0$ and $p_1$.

[[pydi2020adversarial|Pydi and Jog]] define instead the transport cost

$$D_\varepsilon(p_0,p_1)=\inf_{\omega\in\Pi(p_0,p_1)}\mathbb{E}_{(x,x')\sim\omega}\mathbf{1}\{\rho(x,x')>2\varepsilon\}$$

on a metric space with distance $\rho$: a coupled pair contributes one when its two points are more than $2\varepsilon$ apart (Definition 1). For closed metric balls $N(x)=\{x':\rho(x,x')\le\varepsilon\}$, the two costs agree when the metric space is geodesic. They need not agree in a general metric space: on a two-point space whose points are at distance $3\varepsilon/2$, the closed balls are disjoint while the points are not more than $2\varepsilon$ apart, so $T_N=1$ and $D_\varepsilon=0$ for point masses at the two points.

> [!notation]
> - $N$ — the neighborhood map: $N(x)$ is the set of inputs the adversary may move $x$ to.
> - $p_0$ — the class-conditional distribution of the inputs carrying the negative label.
> - $p_1$ — the class-conditional distribution of the inputs carrying the positive label.
> - $\omega$ — a coupling of $p_0$ and $p_1$: a joint distribution with these marginals.
> - $\Pi(p_0,p_1)$ — the set of couplings of $p_0$ and $p_1$.
> - $T_N(p_0,p_1)$ — the adversarial transport cost between $p_0$ and $p_1$ for the neighborhood map $N$.
> - $D_\varepsilon(p_0,p_1)$ — the transport cost of Pydi and Jog: the least probability that two coupled inputs are at distance more than $2\varepsilon$.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\rho$ — the distance on $\mathcal{X}$ in the metric special case.

```quote
The adversarial constraint information $N$ can be encoded into the following cost function $c_{N}:\mathcal{X}\times\tilde{\mathcal{X}}\to\mathbb{R}$: $c_{N}(x,\tilde{x})=\mathbf{1}[\tilde{x}\not\in N(x)]$.

The composition of $c_{N}$ and $c_{N}^{\top}$ (i.e. $c_{N}$ with the arguments flipped) has simple combinatorial interpretation: $(c_{N}\circ c_{N}^{\top})(x,x^{\prime})=\mathbf{1}[N(x)\cap N(x^{\prime})=\varnothing]$.
```

## Remarks

- The source defines the transport cost as the infimum of the expected cost over couplings ([[bhagoji2019lower]], Definition 1); its composition `c_N` with its transpose is one when the perturbation neighborhoods of two points are disjoint. [[pydi2020adversarial]] defines $D_\varepsilon$ with the cost $\mathbf{1}\{\rho(x,x')>2\varepsilon\}$ (Definition 1); the two costs coincide for closed metric balls in a geodesic metric space, but not in every metric space.
- A pair at cost zero is called adversarially indistinguishable by [[bhagoji2019lower]], Section 3.2: no adversary choice can be correct for both classes. This is why the transport cost is a geometric quantity of the class-conditionals alone, independent of a classifier.
- For metric balls the cost depends on the class-conditional distributions only through the optimal coupling and the distance to the other class; no dimension is assumed.
