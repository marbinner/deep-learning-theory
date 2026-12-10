---
type: assumption
summary: For every concept of the family other than the prompt concept, the Kullback–Leibler divergences that the tokens of one example give about the prompt concept outweigh the error terms from the mismatch between the two distributions.
axis: target
source: "[[xie2022explanation]]"
locator: "Condition 1"
review: draft
---

Let $p^{j}_{c}(o)$ be the probability that the pretraining distribution given concept $c$ assigns to the token $o$ at position $j$ of an example, given its first $j-1$ tokens, and let $p^{j}_{\mathrm{prompt}}(o)$ be the analogous probability under the prompt distribution. Write $\mathrm{KL}_j(c^\star \Vert c)$ for the expectation, over the first $j-1$ tokens of an example drawn from the prompt distribution, of the Kullback–Leibler divergence between $p^{j}_{\mathrm{prompt}}$ and $p^{j}_{c}$. Let $\varepsilon_{\mathrm{start}}$ and $\varepsilon_{\mathrm{delim}}$ be the two error terms that the mismatch between the prompt distribution and the pretraining distribution leaves at the start and at the delimiter of each example, as defined in the source. The prompt concept $c^\star$ is **distinguishable** when for every concept $c$ in the family $\mathcal{C}$ with $c \neq c^\star$,

$$\sum_{j=1}^{k} \mathrm{KL}_j(c^\star \Vert c) > \varepsilon_{\mathrm{start}} + \varepsilon_{\mathrm{delim}},$$

where $k$ is the length of an example.

> [!notation]
> - $c$ — the latent concept of a document: a hidden Markov model drawn from the prior $p(c)$.
> - $\mathcal{C}$ — the family of latent concepts of a pretraining distribution, each a hidden Markov model over tokens.
> - $\mathrm{KL}_j(c^\star \Vert c)$ — the signal about the prompt concept that the token at position $j$ of an example gives: the expected Kullback–Leibler divergence between the next-token distributions of the prompt distribution and of the concept $c$, over the first $j-1$ tokens.
> - $\varepsilon_{\mathrm{start}}$ — the error term from the mismatch between the prompt start distribution and the pretraining distribution at the first token of an example.
> - $\varepsilon_{\mathrm{delim}}$ — the error term from the mismatch at the delimiter token that ends an example.

```quote
#### Condition 1 (Distinguishability) . We define ${\theta^{*}}$ to be distinguishable if for all $\theta\in\Theta,\theta\neq{\theta^{*}}$, [...] When the signal from KL divergence (LHS) is larger than the error terms, Equation 14 is satisfied (Figure 2). For larger example lengths $k$, the LHS increases, improving distinguishability. Intuitively, larger example lengths increase the proportion of the prompt sampled from the pretraining distribution by providing more evidence for Bayesian inference.
```

## Remarks

- The source writes the distinguishability condition with `θ*` for the prompt concept and `θ` for the other concepts, and indexes the error terms by `θ`; this wiki writes them $c^\star$ and $c$ and drops the index on the error terms, whose values do not depend on the concept.
- The condition is the signal-to-error ratio of [[In-context learning is implicit Bayesian inference over latent concepts]]: the left-hand side is what the tokens of the examples say about the prompt concept, the right-hand side what the mismatch between the prompt distribution and the pretraining distribution costs. When it holds for every other concept, the likelihood ratio of every concept other than $c^\star$ goes to zero as the number of examples grows.
- The condition fails when some concept of the family is close to $c^\star$ in output distribution; [[In-context learning is implicit Bayesian inference over latent concepts]] then bounds the error instead of driving it to the optimum.
- The condition is stated per prompt concept. The source's Theorem 1 assumes it for the prompt concept of the task; it does not ask that every concept of the family be distinguishable from every other.
