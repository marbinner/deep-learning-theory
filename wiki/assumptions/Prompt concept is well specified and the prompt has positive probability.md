---
type: assumption
summary: The prompt concept belongs to the family of concepts of the pretraining distribution, and the regularity bounds of the source hold.
axis: target
source: "[[xie2022explanation]]"
locator: "Assumptions 3, 4 and 5"
review: draft
---

The prompt of an in-context task is generated from a prompt concept $c^\star$ that belongs to the family $\mathcal{C}$ of concepts of the pretraining distribution ([[pretraining documents from a mixture of hidden Markov model concepts]]): $c^\star \in \mathcal{C}$. Three regularity bounds hold: every transition of the hidden Markov model of $c^\star$ has probability above a positive constant, the start hidden state of $c^\star$ has probability at least that constant, every token of the vocabulary can be emitted from some hidden state of $c^\star$ with probability above it, and the prior $p(c)$ has support over the whole family $\mathcal{C}$ and is bounded above. The prompt start distribution is close in total variation distance to the hidden-state distributions of $c^\star$ that follow a delimiter, within a quarter of the margin between the most likely and the second most likely output of the query. The regularity bounds mainly ensure that the prompt is not zero probability under $c^\star$; the hypothesis that it is not is [[the prompt has positive probability under the prompt concept]].

> [!notation]
> - $c^\star$ — the prompt concept: the concept from which the examples of the prompt are generated.
> - $c$ — the latent concept of a document: a hidden Markov model drawn from the prior $p(c)$.
> - $\mathcal{C}$ — the family of latent concepts of a pretraining distribution, each a hidden Markov model over tokens.

```quote
#### Assumption 3 (Distribution shift from prompt start distribution) . [...] We assume that the prompt start distribution $p_{\text{prompt}}$ is close in TV distance to all hidden transition distributions (under ${\theta^{*}}$) starting from a delimiter hidden state: [...] Here, $\Delta=p_{\text{prompt}}(y_{\text{max}}|x_{\text{test}})-\max_{y\neq y_{\text{max}}}p_{\text{prompt}}(y|x_{\text{test}})$ is the margin between the most likely label [...] and the second most likely label. [...] #### Assumption 4 (Well-specification) . The prompt concept ${\theta^{*}}$ is in $\Theta$. [...] #### Assumption 5 (Regularity) . The pretraining distribution $p$ satisfies: 1) Lower bound on transition probability for the prompt concept ${\theta^{*}}$: [...] 2) Start hidden state is lower bounded: [...] 3) All tokens can be emitted: [...] 4) The prior $p(\theta)$ has support over the entire concept family $\Theta$ and is bounded above everywhere.
```

## Remarks

- The source writes the prompt concept as `θ*`; this wiki writes it $c^\star$.
- The condition is the target half of the setting of [[In-context learning is implicit Bayesian inference over latent concepts]]; the data half is [[pretraining documents from a mixture of hidden Markov model concepts]] and [[prompts from one concept of the mixture]].
- Well-specification is what makes the optimal predictor attainable: the source says that if the prompt had zero probability under $c^\star$, Bayesian inference could not infer the prompt concept.
- The delimiter assumptions of the source (Assumptions 1 and 2) say that a fixed set of hidden states emits the delimiter token deterministically and that transitions to it are bounded above and below; the source treats them as part of the setting of its theorems.
