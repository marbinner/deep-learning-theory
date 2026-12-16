---
type: result
summary: The empirical kernel of a random initialization of a network that realizes a computation skeleton enough times is uniformly close to the compositional kernel of the skeleton, for activations bounded with bounded derivatives.
rigor: proved
kind: theorem
provenance: published
source: "[[daniely2016toward]]"
locator: "Theorem 2"
assumes: ["[[C-bounded activations with bounded derivatives]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Conjugate kernel (definition)]]"]
about: ["[[Conjugate kernel]]"]
review: draft
---

Let a fully connected network realize a computation skeleton $\mathcal{S}$ whose activations are normalized — the squared expectation of each activation under the standard normal is one — and whose every activation meets [[C-bounded activations with bounded derivatives]], with replication $r$: every node of the skeleton is realized by $r$ independent units, so the network is the $r$-fold realization $\mathcal{N}(\mathcal{S}, r)$ of the skeleton. Draw its weights at random, independently across the $r$ copies of each node. Then for every accuracy $\varepsilon > 0$ and failure probability $\delta \in (0, 1)$, if

$$r \geq \frac{(4C^{4})^{\mathrm{opt}(\mathcal{S})+1} \log\left(8|\mathcal{S}|/\delta\right)}{\varepsilon^{2}},$$

with probability at least $1 - \delta$ over the initialization, the empirical kernel $\kappa_{\mathbf{w}}$ of the random weights $\mathbf{w}$ — the kernel of the normalized features of the output layer at that initialization — satisfies

$$\left|\kappa_{\mathbf{w}}(x, x') - \kappa_{\mathcal{S}}(x, x')\right| \leq \varepsilon$$

for every pair of inputs $x, x'$. The compositional kernel $\kappa_{\mathcal{S}}$ is Definition 5 of [[daniely2016toward]], the kernel of the output node of the skeleton, with no bias term; it is not the kernel of [[Conjugate kernel (definition)]] as written, which carries the bias variance $\sigma_b^2$ as an additive term: the two recursions are the same up to that term, and neither source states that they agree. The required replication is polynomial in the size of the skeleton when its depth is logarithmic, and for ReLU activations the bound holds with only quadratic dependence on the depth (Theorem 3 of the source).

```quote
Let ${\cal S}$ be a skeleton with $C$-bounded activations. Let ${\mathbf{w}}$ be a random initialization of ${\cal N}={\cal N}({\cal S},r)$ with

$$r\geq\frac{(4C^{4})^{0pt({\cal S})+1}\log\left({8|{\cal S}|}/{\delta}\right)}{\epsilon^{2}}\,.$$

Then, for all ${\mathbf{x}},{\mathbf{x}}^{\prime}$, with probability of at least $1-\delta$,

$$|k_{\mathbf{w}}({\mathbf{x}},{\mathbf{x}}^{\prime})-k_{\cal S}({\mathbf{x}},{\mathbf{x}}^{\prime})|\leq\epsilon\,.$$
```

> [!notation]
> - $\mathcal{S}$ — the computation skeleton the network realizes: its DAG of computations, with one node per layer operation; $|\mathcal{S}|$ its number of nodes.
> - $r$ — the replication: every node of the skeleton is realized by $r$ independent units of the network.
> - $\mathrm{opt}(\mathcal{S})$ — the depth of the skeleton: the maximal length of a path from an input node to a node of $\mathcal{S}$.
> - $C$ — the constant of [[daniely2016toward]] that bounds the activation and its first two derivatives by $\lVert \varphi \rVert\, C$, where $\lVert \varphi \rVert$ is the $L_2$ norm of the activation under the standard normal.
> - $\delta$ — the failure probability: the statement holds with probability at least $1 - \delta$ over the initialization.
> - $\varepsilon$ — the accuracy of the approximation, in the value of the kernel.
> - $\mathbf{w}$ — the random initialization of the weights of the network.
> - $\kappa$ — a kernel on pairs of inputs: $\kappa_{\mathbf{w}}$ is the empirical kernel of the initialization $\mathbf{w}$, the inner product of the normalized output-layer features of the network at it, and $\kappa_{\mathcal{S}}$ is the compositional kernel of the skeleton $\mathcal{S}$, defined by induction on its nodes in Definition 5 of [[daniely2016toward]].

## Proof

The source proves it in Section 5 (Theorem 2): with the replication $r$ above, the empirical kernel concentrates on the compositional kernel of the skeleton, by a union bound over the nodes of the skeleton and a concentration argument on the $r$ independent copies of each node; the $C$-boundedness of the activations with bounded derivatives is what the concentration needs.

## Remarks

- The result is about a finite random initialization of a finite network, not a limit as the width grows: it says the kernel of a network that realizes the skeleton enough times is already close to the deterministic kernel of the skeleton.
- The bound on $r$ carries the factor $(4C^4)^{\mathrm{opt}(\mathcal{S})+1}$; the source notes that at logarithmic depth the bound is polynomial, and that for ReLU activations Theorem 3 gives $r \gtrsim \mathrm{opt}^{2}(\mathcal{S}) \log(|\mathcal{S}|/\delta)/\varepsilon^{2}$, at the cost of $\varepsilon \lesssim 1/\mathrm{opt}(\mathcal{S})$.
- The companion theorems of the source (Theorems 4 and 5) turn the closeness of the kernels into a closeness of the kernel spaces: the functions a network expresses by varying only its output layer, at bounded norm, approximately fill the bounded-norm ball of the compositional kernel space, in both directions.
- The ReLU case is stated separately because the rectified linear unit does not meet [[C-bounded activations with bounded derivatives]]: its second derivative is a measure, not a bounded function.
- The accuracy $\varepsilon$ is the accuracy of the approximation, in the value of the kernel; the failure probability is $\delta$.