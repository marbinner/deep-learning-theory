---
type: result
summary: "Under algorithm stability, sequential training with auxiliary labels and Lipschitz learned module functions, a network whose modules align with an algorithm's steps at value M learns the target with at most M samples, up to constants."
rigor: proved
kind: theorem
provenance: published
source: "[[xu2019whatchan]]"
locator: "Theorem 3.6"
assumes: ["[[Algorithm stability under perturbed inputs]]", "[[Sequential training with auxiliary labels]]", "[[Learned module functions are Lipschitz]]"]
uses: ["[[Algorithmic alignment (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Algorithmic alignment]]"]
review: draft
---

Fix $\varepsilon$ and $\delta$. Suppose the training universes $\{U_i, y_i\}_{i=1}^M$ are drawn from the distribution $\mathcal{U}$ of the task, with $|U_i| < N$ and $y_i = g(U_i)$, and let the modules $G_1, \ldots, G_r$ of the network be its MLP modules in sequential order. Suppose $G$ and $g$ $(M, \varepsilon, \delta)$-algorithmically align via the functions $\psi_1, \ldots, \psi_r$ ([[Algorithmic alignment (definition)]]). Under [[Algorithm stability under perturbed inputs]], [[Sequential training with auxiliary labels]] and [[Learned module functions are Lipschitz]], $g$ is $(M, O(\varepsilon), O(\delta))$-learnable by $G$: the network learns the target with at most $M$ training universes, error $O(\varepsilon)$ and failure probability $O(\delta)$, the Lipschitz constants and the universe size going into the $O(\varepsilon)$ and $O(\delta)$.

```quote
(Algorithmic alignment improves sample complexity). [...] Fix $\epsilon$ and $\delta$. Suppose $\left\{S_{i},y_{i}\right\}_{i=1}^{M}\sim\mathcal{D}$, where $|S_{i}|<N$, and $y_{i}=g(S_{i})$ for some $g$. Suppose $\mathcal{N}_{1},...,\mathcal{N}_{n}$ are network $\mathcal{N}$’s MLP modules in sequential order. Suppose $\mathcal{N}$ and $g$ $(M,\epsilon,\delta)$-algorithmically align via functions $f_{1},...,f_{n}$. Under the following assumptions, $g$ is $(M,O(\epsilon),O(\delta))$-learnable by $\mathcal{N}$. [...] In our analysis, the Lipschitz constants and the universe size are constants going into $O(\epsilon)$ and $O(\delta)$.
```

> [!notation]
> - $\mathcal{U}$ — the distribution of the training universes of the task; this wiki reserves $\mathcal{D}$ for the distribution of the data, and the universe here is one training example.
> - $U_i$ — the $i$-th training universe: the set of objects one training example is drawn from; the source writes it `S_i`, and this wiki reserves `S` for the training sample.
> - $N$ — a bound on the size of a universe; the source writes it `N`.
> - $M$ — the alignment value of the network with the target, as in [[Algorithmic alignment (definition)]]; here it is also the number of training universes the bound uses.
> - $\varepsilon$, $\delta$ — the error parameter and the failure probability, as in that definition.
> - $\psi_j$ — the correct function of module $j$, as in that definition; the source writes it `f_j`.
> - $G$ — the network, with its modules $G_i$; the source writes it `\mathcal{N}`.

## Proof

The source proves it in its Appendix D: it trains the modules one after another, bounds the error each learned module makes on the inputs of the next one with [[Algorithm stability under perturbed inputs]] and [[Learned module functions are Lipschitz]], and adds the errors over the $r$ modules, each of which is learned with sample complexity at most $M/r$ by the alignment.

## Remarks

- The theorem is stated for a network whose modules are MLPs in sequential order (Theorem 3.6: "Suppose $\mathcal{N}_{1},...,\mathcal{N}_{n}$ are network $\mathcal{N}$'s MLP modules in sequential order"), so the architecture it holds for is recorded as the [[Multilayer perceptron]], as in the note of Theorem 3.5; the source names no model system, and the statement determines a bound on the number of samples rather than naming a phenomenon, so it records no `shows`.
- The theorem is a bound on the number of samples that suffices, in a setting the source itself calls simplifying: the modules are trained with auxiliary labels that are not available in practice, and the source leaves the sample complexity of end-to-end learning to future work (Section 3.2).
- The conclusion reads $O(\varepsilon)$ and $O(\delta)$: the constants $L_0$, $L_1$ and the universe size go into them, so the statement says the sample complexity bound decreases with the alignment value $M$ at fixed error and failure probability, up to constants.
- The theorem says nothing about which alignment a network has: [[Better alignment of an MLP module with a polynomial target grows with its degree]] computes the sample complexity of one kind of module, and the corollary below compares two architectures through it.
- The experiments of the source train end to end, without auxiliary labels (Section 3.2), and report that the test accuracy of a four-iteration GNN rises by 23% when the training set grows from 40,000 to 80,000 points, against 0.2% for Deep Sets (Section 4, Figure 4).