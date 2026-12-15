---
type: definition
kind: property
summary: "A singular point of an algebraic network's neurovariety that is realized by a full parameter outside the closure of functions realized by non-full parameters."
source: "[[graziani2026exceptional]]"
locator: "Definition 2.1"
review: draft
---

Let $G$ be an algebraic network with parameter space $\mathcal{W}$ and realization map $\Phi_G\colon\mathcal{W}\to\mathcal{A}$ into an ambient space of polynomial maps, with neurovariety $\mathcal{Z}(G)=\overline{\Phi_G(\mathcal{W})}$. Let $\mathcal{D}_{\mathrm{arch}}(G)$ be the architectural degeneration locus, the closure of the functions realized by parameters that are not full. The **exceptional locus** of $G$ is

$$\mathcal{E}(G) = \bigl(\operatorname{Sing}\mathcal{Z}(G) \cap \Phi_G(\mathcal{W})\bigr) \setminus \mathcal{D}_{\mathrm{arch}}(G),$$

and its elements are the **exceptional singularities** of $G$: singular points of the neurovariety that are realized by a full parameter and are not limits of functions realized by non-full parameters.

```quote
#### Definition 2.1 .

Let $X$ be an algebraic network. The exceptional locus of $X$ is

$$\mathcal{E}\left(X\right)=\left(\Sing\mathcal{F}\left(X\right)\cap\Phi_{X}\left(\mathcal{W}\right)\right)\setminus\mathcal{D}_{\mathrm{arch}}\left(X\right)$$

and we refer to its elements as exceptional singularities.
```

> [!notation]
> - $G$ — the algebraic network.
> - $\mathcal{W}$ — the parameter space of the network.
> - $\Phi_G$ — the realization map from parameters to polynomial functions.
> - $\mathcal{A}$ — the ambient space of polynomial maps.
> - $\mathcal{Z}(G)$ — the neurovariety, the Zariski closure of the realized functions.
> - $\operatorname{Sing}$ — the singular locus of a variety.
> - $\mathcal{D}_{\mathrm{arch}}(G)$ — the architectural degeneration locus.
> - $\mathcal{E}(G)$ — the exceptional locus of the network.

## Remarks

- The source writes the network as $X$; this page writes $G$ so that $X$ keeps its wiki meaning of the training-input matrix. It also writes the neurovariety as $\mathcal{F}(X)$; this page writes $\mathcal{Z}(G)$ because $\mathcal{F}$ is the wiki's function class.
- The source defines algebraic networks over the complex numbers $\mathbb{C}$ with monomial activations and no biases (Section 1) and defines a parameter as full when every layer matrix has maximal rank, no hidden neuron has a vanishing incoming row or outgoing column, and no two hidden neurons in a layer have proportional incoming rows (Definition 1.5).
- The source notes that outside $\mathcal{D}_{\mathrm{arch}}(G)$ every parameter over a point of $\mathcal{Z}(G)$ is full, so a singular point realized by a full parameter is a defect of the parametrization rather than of the parameter space (Section 1 and Section 2).
- If $G$ is filling or is a fully connected linear network, the source observes that $\mathcal{E}(G)=\emptyset$ (Examples 2.2 and 2.3).

> [!notation]
> - $\mathbb{C}$ — the complex numbers.
