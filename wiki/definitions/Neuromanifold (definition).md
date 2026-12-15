---
type: definition
kind: object
summary: "The set of functions that a parametric model computes as its parameters vary, the image of its parametrization map."
source: "[[marchetti2025algebra]]"
locator: "Definition 3.1"
review: draft
---

A **neuromanifold** of a parametric model $f(x;\theta)$ with parameter space $\mathcal{W}$ is the set of functions that the model computes as $\theta$ ranges over $\mathcal{W}$,

$$\mathcal{M} = \{ f(\cdot;\theta) : \theta \in \mathcal{W} \} \subseteq \mathcal{A},$$

where $\mathcal{A}$ is an ambient space of functions and $f$ is the model's output on input $x$ with parameters $\theta$. It is the image of the parametrization map

$$\psi\colon \mathcal{W} \to \mathcal{A}, \qquad \theta \mapsto f(\cdot;\theta).$$

When $f$ is algebraic, meaning polynomial in both the parameters and the input, $\mathcal{M}$ is contained in a finite-dimensional linear space of functions and is semialgebraic.

```quote
#### Definition 3.1 .

The neuromanifold of a parametric machine learning model $f$ is:

$$\mathcal{M}:=\{f_{w}\colon\mathcal{X}\rightarrow\mathcal{Y}\mid w\in\mathcal{W}\}.$$

(3)

In other words, the neuromanifold is the image of the parametrization map, denoted by $\varphi\colon\mathcal{W}\rightarrow\mathcal{M}$, $w\mapsto f_{w}$.
```

> [!notation]
> - $\mathcal{M}$ — the neuromanifold, the set of functions the model computes.
> - $\mathcal{W}$ — the parameter space.
> - $\mathcal{A}$ — the ambient space of functions in which the neuromanifold lies.
> - $\psi$ — the parametrization map $\theta\mapsto f(\cdot;\theta)$.

## Remarks

- The source writes the parameters as `w` and the parametrization map as `\varphi`; this page writes $\theta$ for the parameter vector and $\psi$ for the parametrization map, since $\varphi$ is the activation function in this wiki.
- The source's algebraic paragraph (Section 3.1) gives the polynomial-model case: when $f$ is a polynomial in parameters and input, $\mathcal{M}$ is contained in a finite-dimensional linear space $\mathcal{V}$ of functions and is semialgebraic by the Tarski--Seidenberg theorem (lines 165-166).
