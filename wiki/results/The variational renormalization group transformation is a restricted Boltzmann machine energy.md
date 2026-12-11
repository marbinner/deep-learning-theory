---
type: result
summary: Kadanoff's variational renormalization-group transformation is minus the energy of a restricted Boltzmann machine plus the data Hamiltonian, so its coarse-grained Hamiltonian is the Hamiltonian of the hidden layer.
rigor: proved
kind: proposition
provenance: published
source: "[[mehta2014exact]]"
locator: "Section III, Eqs. (18)-(21)"
assumes: ["[[Restricted Boltzmann machine (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
frameworks: ["[[Renormalization group and deep learning]]"]
models: ["[[Restricted Boltzmann machine]]"]
about: ["[[Renormalization group and deep learning]]"]
supports: ["[[Deep networks implement a generalized renormalization group]]"]
review: draft
---

Let $x \in \{0,1\}^d$ be the state of the visible units and $h \in \{0,1\}^m$ that of the hidden units of a [[Restricted Boltzmann machine (definition)]] with energy $E(x,h)$ and partition function $Z$, and let $p(x,h) = \exp(-E(x,h))/Z$ be its joint distribution. Let $q(x) \propto \exp(-G(x))$ be any distribution on the visible states, with Hamiltonian $G$. Define the variational transformation

$$T(x,h) = -E(x,h) + G(x).$$

Then the coarse-grained Hamiltonian $G^{\mathrm{RG}}$ that the variational renormalization group assigns to the hidden units, defined by

$$\exp\bigl(-G^{\mathrm{RG}}(h)\bigr) = \sum_{x} \exp\bigl(T(x,h) - G(x)\bigr),$$

equals the Hamiltonian $G^{\mathrm{RBM}}$ of the hidden units of the machine, $G^{\mathrm{RG}}(h) = G^{\mathrm{RBM}}(h)$, where $p(h) \propto \exp(-G^{\mathrm{RBM}}(h))$ is the marginal of $p$ over the visible units. The marginals of the hidden units are therefore the coarse-grained Boltzmann distributions of the variational renormalization group, and the correspondence between the two schemes is one-to-one.

```quote
In variational RG, the couplings between the hidden and visible spins are encoded by the operators $\mathbf{T}_{\lambda}(\{v_{i}\},\{h_{j}\})$. In RBMs, an analogous role is played by the joint energy function $\mathbf{E}(\{v_{i}\},\{h_{j}\})$. In fact, as we will show below, these objects are related through the equation,

$$\mathbf{T}(\{v_{i}\},\{h_{j}\})=-{\mathbf{E}}(\{v_{i}\},\{h_{j}\})+{\mathbf{H}}[\{v_{i}\}],$$

(18)

where ${\mathbf{H}}[\{v_{i}\}]$ is the Hamiltonian defined in Eq. 3 that encodes the data probability distribution $P(\{v_{i}\})$. This equation defines a one-to-one mapping between the variational RG scheme and RBM based DNNs.
```

> [!notation]
> - $q$ — a probability distribution on the visible states.
> - $G$ — the Hamiltonian of a distribution on the spins: the energy of a configuration, equal to minus the logarithm of its probability up to a constant. The source writes it `H`, which the wiki reserves for the Hessian; $G^{\mathrm{RG}}$ and $G^{\mathrm{RBM}}$ are the coarse-grained Hamiltonian and the Hamiltonian of the hidden units.
> - $T$ — the variational transformation that couples the visible and hidden spins at coupling parameters, which the source writes as `T_λ` with the parameters suppressed here.

## Proof

The source divides the definition of the coarse-grained Hamiltonian by $Z$ and substitutes $T = -E + G$, which gives $\exp(-G^{\mathrm{RG}}(h))/Z = \sum_{x} \exp(-E(x,h))/Z = p(h)$; comparing with the definition of the hidden-unit Hamiltonian of the machine gives $G^{\mathrm{RG}} = G^{\mathrm{RBM}}$ (Section III, Eqs. (19)–(21)). The identity uses only the two definitions and holds for every choice of the energy and of the visible distribution.

## Remarks

- The source states that the correspondence does not rely on the explicit form of the energy and therefore holds for any Boltzmann machine, not only the restricted one (Section III). This note states it for the restricted machine because that is the model whose definition the wiki holds.
- The source writes the visible and hidden states as spins that take the values plus or minus one, and the energy with the opposite sign convention from the wiki's [[Restricted Boltzmann machine (definition)]]; the identity is the same under either convention, and the quote keeps the source's symbols.
- The identity says nothing about how the parameters of the machine are chosen: it holds at every parameter value, and therefore does not depend on the objective, the algorithm or the initialization. The next step of the source's argument, that training the machine by minimizing a divergence performs an approximate renormalization, is a separate claim about the objective.
