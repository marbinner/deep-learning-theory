---
type: result
summary: Decimating every other spin of the one-dimensional Ising model is an exact coarse-graining with coupling recursion tanh J' = tanh^2 J, and a deep network with one layer per decimation implements it.
rigor: proved
kind: proposition
provenance: published
source: "[[mehta2014exact]]"
locator: "Section IV.1, Eq. (24)"
assumes: ["[[Nearest-neighbour Ising model]]", "[[Restricted Boltzmann machine (definition)]]"]
independent-of: [target, initialization, objective, algorithm, regime]
frameworks: ["[[Renormalization group and deep learning]]"]
models: ["[[Restricted Boltzmann machine]]"]
about: ["[[Renormalization group and deep learning]]"]
supports: ["[[Deep networks implement a generalized renormalization group]]"]
review: draft
---

For the [[Nearest-neighbour Ising model]] on a line with $N$ spins and coupling $J$, decimating every other spin is an exact coarse-graining: the remaining spins form a nearest-neighbour Ising model with a coupling $J^{(1)}$ that satisfies

$$\tanh J^{(1)} = \tanh^2 J.$$

Write $J^{(l)}$ for the coupling after $l$ decimations, with $J^{(0)} = J$. The transformation is realized by a layer of a [[Restricted Boltzmann machine (definition)]]: the visible units of the layer are the spins of the chain, the hidden units are the decimated spins, and the coupling between the $l$-th and the $(l+1)$-th layer is $J^{(l)}$. Stacking one layer per decimation gives a deep network whose couplings decrease monotonically to $J = 0$ as the number of layers grows, which is the renormalization-group flow of the chain. The construction uses only half of the visible spins at each step.

```quote
To perform a RG transformation, we decimate (marginalize over) every other spin. This doubles the lattice spacing $a\rightarrow 2a$ and results in a new effective interaction $J^{(1)}$ between spins (see Figure 2). If we denote the coupling after performing $n$ successive RG transformations by $J^{(n)}$, then a standard calculation shows that these coefficients satisfy the RG equations $$\tanh{[J^{(n+1)}]}=\tanh^{2}{[J^{(n)}]},$$ (24) where we have defined $J^{(0)}=J$ [14]. This recursion relationship can be visualized as a one-dimensional flow in the coupling space $J$ from $J=\infty$ to $J=0$. Thus, after performing RG the interactions become weaker and weaker and $J\rightarrow 0$ as $n\rightarrow\infty$.
This RG transformation also naturally gives rise to the deep learning architecture shown in Figure 2. The spins at a given layer of the DNN have a natural interpretation as the decimated spins when performing the RG transformation in the layer below. Notice that the coupled spins in the bottom two layers of the DNNs in Fig. 2B form an “effective” one-dimensional chain isomorphic to the original spin chain. Thus, marginalizing over spins in the bottom layer in the DNN is identical to decimating every other spin in the original spin systems.
```

## Proof

Sum over the spins at the even sites of the chain. Each pair of neighbouring remaining spins is joined through one decimated spin, and the Boltzmann weight of the three-spin segment gives an effective interaction between them whose coupling satisfies $\tanh J' = \tanh^2 J$; the source calls this a standard calculation and gives the result as Eq. (24). The same marginalization is the operation of the restricted Boltzmann machine layer, because the hidden unit of the layer is the decimated spin and the visible units are the two spins it couples to, so the hidden distribution is the coarse-grained one. Iterating the recursion shows that $J^{(l)}$ decreases to zero, since $\tanh J < 1$ for finite $J$.

## Remarks

- The construction is the exact one-dimensional case of the general mapping of [[The variational renormalization group transformation is a restricted Boltzmann machine energy]].
- The source notes an important shortcoming of the architecture: it contains no information about the half of the visible spins that do not couple to the hidden layer (Section IV.1).
- The recursion is for the ferromagnetic model at temperature one. The source writes the coupling as `J` and the number of the decimation as a superscript `n`; this note uses the layer index $l$ for the same superscript.
