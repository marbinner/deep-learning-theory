---
type: result
summary: A continuous equivariant canonicalization followed by a prediction function that is a universal approximator of the equivariant maps of a subgroup gives a model universal for every continuous equivariant map of the group.
rigor: proved
kind: theorem
provenance: published
source: "[[kaba2023equivariance]]"
locator: "Theorem 3.3 and Corollary 3.4"
assumes: ["[[Equivariant network (definition)]]", "[[Continuous equivariant target between representations of a compact group]]"]
independent-of: [data, initialization, objective, algorithm, regime]
models: []
architectures: []
uses: ["[[A non-polynomial activation makes a single hidden layer a universal approximator]]"]
about: ["[[Learned equivariance]]"]
review: draft
---

Let a group $G$ act on an input space $\mathcal{X}$ and on an output space $\mathcal{Y}$, and let a map $\mathrm{model}$ be built by canonicalization: first a canonicalization function $\mathrm{canon}$ maps the input into the group, then a prediction function $\mathrm{pred}$ acts on the transformed input, and the output is transformed back. Suppose $\mathrm{canon}$ and its counterpart on the output are continuous, and that for every group element and every input there is an element of a subgroup $\mathrm{sub} \leq G$ that the canonicalization may pick within its coset, so that composing with $\mathrm{canon}$ is $\mathrm{sub}$-equivariant up to that choice. If $\mathrm{pred}$ is a universal approximator of continuous $\mathrm{sub}$-equivariant maps, then $\mathrm{model}$ is a universal approximator of every continuous $G$-equivariant map on a compact set: for any continuous $G$-equivariant target, any compact subset of the input space and any accuracy, a choice of parameters gets the composition within that accuracy of the target everywhere on the compact set. In particular, with a $G$-equivariant continuous canonicalization and a multilayer perceptron as the prediction function — a universal approximator for every $\mathrm{sub}$ — the composition is universal for $G$-equivariant maps.

```quote
Let $\phi$ be a $G$-equivariant parameterized function given by Equation 2 and satisfying Equation 3 with $K\leq G$. Suppose that the canonicalization functions $h$ and $h^{\prime}$ are continuous. Then $\phi$ is a universal approximator of $G$-equivariant functions if the prediction function $\mathbf{f}$ is a universal approximator of $K$-equivariant functions. [...] A $G$-equivariant parameterized function $\phi$ written as Equation 2 with a $G$-equivariant continuous canonicalization function and a multilayer perceptron (MLP) as a prediction function is a universal approximator of $G$-equivariant functions.
```

> [!notation]
> - $\mathrm{canon}$ — the canonicalization function: it maps an input to an element of the group. The source writes it `h`; the wiki reads the prime on `h` as its own symbol, so the counterpart of the canonicalization on the output is written with the same upright name and a prime.
> - $\mathrm{model}$ — the compositional model: the canonicalization followed by the prediction function and the output transformation. The source writes it `\boldsymbol{\phi}`; the wiki reads the bold phi as the activation $\varphi$, so the composition gets an upright name.
> - $\mathrm{pred}$ — the prediction function, applied to the canonicalized input. The source writes it `\mathbf{f}`; the wiki gives `f` to the function a model computes, so the prediction function gets an upright name.
> - $\mathrm{sub}$ — a subgroup of $G$: the part of the symmetry the prediction function must respect itself. The wiki's $K$ is a kernel, so the subgroup is written $\mathrm{sub}$ here.

## Proof

In the source: Theorem 3.3, proved in its Appendix E, with Corollary 3.4 as the case of the trivial subgroup. The argument is the standard compactness argument for universal approximators: the canonicalization maps the compact set into the group, where continuity gives a uniform bound, and the prediction function's approximation error on the canonicalized inputs carries through the continuous canonicalization and its output counterpart.

## Remarks

- The universality is of the function class, not of training: the source proves that such a composition can represent every continuous equivariant map, and says nothing about whether gradient descent finds the parameters, nor about the sample complexity of learning them. The theorem names no model system and no architecture of its own — it is a statement about the composition of a canonicalization function with a prediction function, for any groups, spaces and continuous maps — so `models` and `architectures` are left empty and the result sits in the row of no setting; the multilayer perceptron of the last sentence of the statement is the prediction function of Corollary 3.4, one admissible choice, not the architecture the theorem is about.
- The equivariance of the composition is exact only in so far as the canonicalization is equivariant in the sense of the source's condition; a learned canonicalization satisfies it only approximately, as the source's experiments in Section 5 show.
- The theorem says the expressivity of the prediction function is the only requirement: a non-universal equivariant canonicalization can be paired with a multilayer perceptron and the whole composition is still universal, which is what the source reads as its advantage over group convolutional architectures.
- The subgroup $\mathrm{sub}$ trades equivariance between the two parts: the larger $\mathrm{sub}$, the more the prediction function must itself respect, and the source notes that this reduces its number of independent parameters, which can help generalization and efficiency.