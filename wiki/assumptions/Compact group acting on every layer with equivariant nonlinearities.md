---
type: assumption
summary: "A compact group acts by norm-preserving linear maps on the input, every hidden layer and the output of a network, every nonlinearity commutes with it, and some allowed weights are equivariant."
axis: architecture
source: "[[nordenfors2025optimization]]"
locator: "Section 3, Assumptions 1 and 2"
uses: ["[[Equivariant layers of an admissible architecture]]", "[[Group representation]]"]
review: draft
---

A network is a composition of linear layers and fixed nonlinearities, with weights in the affine space $\mathcal{A}$ of [[Equivariant layers of an admissible architecture|admissible weights]]. A compact group $G$ acts on the input, on every hidden layer and on the output by representations $\varrho_0,\dots,\varrho_L$ that preserve the inner product. Every nonlinearity commutes with the action on its layer. At least one admissible weight vector is equivariant, so $\mathcal{A}_G$ is not empty.

```quote
The group $G$ is compact, and is acting on all hidden spaces $X_{i}$ through unitary representations $\rho_{i}$. The spaces $\Homm_{G}(X_{i},X_{i+1})$ are all non-empty. [...] The non-linearities $\sigma_{i}:X_{i+1}\to X_{i+1}$ are equivariant.
```

> [!notation]
> - $G$ — the group that acts on every layer.

## Remarks

- All finite groups and the rotation groups are compact. The group of all translations and rotations of space is not.
- Preserving the inner product is no real restriction: for a compact group the inner product of each layer can be redefined so that the group preserves it.
- An activation that acts on each pixel commutes with every action that moves pixels around. It does not in general commute with an action that mixes channels.
- The condition does not say that the network is equivariant. It says that the architecture contains equivariant networks.
- [[nordenfors2024ensembles]] works under the same condition.
