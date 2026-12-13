---
type: result
summary: A one-hidden-layer ReLU function has a continuum of width-two parameterizations indexed by a mixing angle, and the only permutation of the two units exchanges the ends of the family, so the path between matched models generically leaves it.
rigor: proved
kind: proposition
provenance: published
source: "[[lin2026spectral]]"
locator: "Section 3, Example 1"
about: ["[[Permutation symmetry and model merging]]"]
assumes: []
independent-of: [data, target, objective, initialization, algorithm, regime]
excludes: ["[[Linear mode connectivity modulo permutation]]"]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Permutation symmetry of a neural network]]", "[[Loss barrier along a linear path]]"]
review: draft
---

Fix a unit vector $w \in \mathbb{R}^d$ whose ReLU activation $h(x) = \varphi(w^\top x)$ is not identically zero on the data, and for each angle $\psi \in [0, \pi/2]$ take the [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network]] of width two whose first layer has rows $(\cos\psi)\, w^\top$ and $(\sin\psi)\, w^\top$ and whose readout has entries $\cos\psi$ and $\sin\psi$. By the positive homogeneity of the ReLU its output is

$$\cos\psi\,\varphi\bigl((\cos\psi)\, w^\top x\bigr) + \sin\psi\,\varphi\bigl((\sin\psi)\, w^\top x\bigr) = (\cos^2\psi + \sin^2\psi)\, \varphi(w^\top x) = h(x),$$

for every $\psi$: the family is a continuum of parameterizations of the one function $h$, with one active and one inactive unit at the ends $\psi \in \{0, \pi/2\}$ and two duplicate units at $\psi = \pi/4$. The only nontrivial permutation of the two hidden units is the transposition $P$, which acts by $\psi \mapsto \pi/2 - \psi$: it matches the two ends of the family and no other pair of angles. Given two parameter vectors of the family with angles $\psi_1$ and $\psi_2$, a permutation matching can only choose the closer of $\theta_1$ and $P(\theta_1)$ to $\theta_2$, and in general cannot identify the two weight vectors; the straight path between the matched parameters generically leaves the set of parameterizations of $h$, and under the squared loss against $h$ can thus incur a positive [[Loss barrier along a linear path|loss barrier]].

```quote
In the cases $\varphi\in\{0,\pi/2\}$, the feature ${\bm{w}}$ is represented by a model with one active and one inactive neuron, respectively. In the other extreme $\varphi=\pi/4$, the feature is implemented by two duplicate neurons. Permutations acting on the hidden units cannot match all of these equivalent factorisations, as illustrated in Fig. 2. The only nontrivial permutation of hidden units here is a transposition ${\bm{P}}$, which acts by reflection across the diagonal (i.e., $\varphi\mapsto\pi/2-\varphi$). E.g., starting from $\varphi=0$, this permutation can move the weights to $\pi/2$, i.e., move the active neuron from one coordinate to another, but it cannot split or merge the neurons to obtain any parameterisation in between with $\varphi\in(0,\pi/2)$. [...] In other words, given two parameter vectors ${\bm{\theta}}^{A}$ and ${\bm{\theta}}^{B}$ with associated angles $\varphi^{A}$, $\varphi^{B}$, matching can only choose the closer among ${\bm{\theta}}^{A}$ and ${\bm{P}}({\bm{\theta}}^{A})$ to ${\bm{\theta}}^{B}$, but in general cannot identify the two weight vectors perfectly. Further, interpolation in weight space between the matched models will generically leave the solution manifold and can thus incur a loss barrier (e.g., under squared loss against $h$).
```

> [!notation]
> - $\psi$ — the mixing angle of the two units of the width-two family, in $[0, \pi/2]$; the source writes it `φ`, the same letter it uses for the ReLU.
> - $P$ — the transposition of the two hidden units, the only nontrivial permutation of them.
> - $h$ — the one-hidden-layer ReLU function $x \mapsto \varphi(w^\top x)$ that the whole family parameterizes.
> - $z$ — a real scalar, the argument of the activation in the proof.
> - $\alpha_1$, $\alpha_2$, $\beta_1$, $\beta_2$ — the nonnegative coefficients of the general width-two parameterizations of $h$ the footnote describes: the first layer has rows $(\alpha_1 w^\top; \beta_1 w^\top)$ and the readout $(\alpha_2; \beta_2)$, normalised so that $\alpha_1\alpha_2 + \beta_1\beta_2 = 1$; the family of the statement is the one with $\alpha_1 = \alpha_2 = \cos\psi$ and $\beta_1 = \beta_2 = \sin\psi$.

## Proof

The source gives it in Section 3, Example 1. By positive homogeneity, $\varphi(\lambda z) = \lambda \varphi(z)$ for $\lambda \geq 0$ and any $z \in \mathbb{R}$, so the network with rows $(\cos\psi)\, w^\top$, $(\sin\psi)\, w^\top$ and readout $(\cos\psi, \sin\psi)$ computes $(\cos^2\psi + \sin^2\psi)\,\varphi(w^\top x) = \varphi(w^\top x)$ for every $\psi \in [0, \pi/2]$. The transposition of the two units acts on the rows and the readout entries by reflection across the diagonal, $\psi \mapsto \pi/2 - \psi$; it is the only nontrivial permutation, so it matches $\psi_1$ to $\psi_2$ only when $\psi_2 \in \{\psi_1, \pi/2 - \psi_1\}$, and for the other pairs the interpolation between the parameter vectors generically leaves the solution manifold of $h$.

## Remarks

- The example is about the parameterization of one function, not about a trained network's loss landscape: it says the equivalence class of $h$ under permutation symmetry is finite while the class of parameterizations that compute $h$ exactly is a continuum, so no permutation can carry one factorization to an arbitrary other.
- The barrier is generic rather than exhibited: the source says the interpolation "will generically leave the solution manifold and can thus incur a loss barrier (e.g., under squared loss against $h$)", without computing the loss at any point of the segment for any pair of angles. [[A pair of perfectly fitting networks can fail to be linearly mode connected modulo permutation]] exhibits a failure with a specific task and two networks; this example shows instead that the failure is already present in the simplest family of factorizations of one function.
- The example motivates the non-bijective correspondences of [[lin2026spectral]]: if the same function has factorizations that permutations cannot reach, a matching method restricted to permutations cannot find the right coordinates in general.
- The statement is about exact same-function networks. It says nothing about networks that are only approximately equal as functions, which is the setting of the experiments of [[lin2026spectral]], and it does not say which pairs of trained networks land on which factorizations.
- The source footnotes that among all parameterizations of $h$ with nonnegative coefficients normalised so that $\alpha_1\alpha_2 + \beta_1\beta_2 = 1$ — the product normalisation of the two layers' coefficients, not a sum — the family above is exactly the ones of minimum squared weight norm, with the angle split evenly between the two layers. The footnote gives no further reason for taking the family as the natural set of parameterizations.
- The source writes the angle `φ`, the network function `f_θ`, the weight vector `w`, the transposition `P` and the ReLU `σ`; this note writes the angle $\psi$ and the ReLU $\varphi(\cdot)$ as applied to its argument, because the wiki's $\varphi$ is the activation function and `φ` in the quote is the source's angle.