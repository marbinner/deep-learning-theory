---
type: definition
kind: property
summary: "The decision problem that asks, given a generator and a string, whether the generator can output the string with positive probability."
axis: algorithm
source: "[[kalavasis2024limits]]"
locator: "Definitions 5 and 6"
review: draft
---

Let $\mathcal{E}$ be a generator distribution over the countable domain $\mathcal{X}$ of a [[Statistical language generation (definition)|statistical language generation]] task, represented by a Turing machine. The **membership oracle problem** $\mathsf{MOP}(\mathcal{E})$ takes a description of $\mathcal{E}$ and a string $x\in\mathcal{X}$ and outputs Yes when $x\in\operatorname{supp}(\mathcal{E})$ and No otherwise. The problem is **decidable** when some Turing machine answers it correctly on every input. The membership oracle problem is decidable for a generating algorithm if it is decidable for the induced generator $\mathcal{G}_n(\mathcal{T}_n)$ at every sample size and every sample $\mathcal{T}_n$.

```quote
#### Definition 5 (Membership Oracle Problem) .

Given a generator $\mathpzc{G}$,
the membership oracle problem for $\mathpzc{G}$, denoted as $\mathsf{MOP}(\mathpzc{G})$, is defined as follows: given the description of $\mathpzc{G}$ and a string $x$, output Yes if $x\in\operatorname{supp}(\mathpzc{G})$ and output No otherwise.

[...]

#### Definition 6 (MOP for Generating Algorithms) .

The membership oracle problem is decidable for a generating algorithm $(\mathpzc{G}_{n})$ if, for any $n\in\mathbb{N}$ and any $S\subseteq\euscr{X}^{n}$,
$\mathsf{MOP}(\cdot)$ is decidable for the induced generator $\mathpzc{G}=\mathpzc{G}_{n}(S)$.
```

> [!notation]
> - $\mathcal{E}$ — a generator distribution over the domain, represented by a Turing machine.
> - $\mathsf{MOP}(\mathcal{E})$ — the membership oracle problem for generator $\mathcal{E}$.
