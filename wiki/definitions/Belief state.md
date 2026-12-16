---
type: definition
kind: quantity
summary: "The observer's probability distribution over the hidden states of a data-generating process, given the tokens observed so far; the state of the optimal predictor."
source: "[[shai2024belief]]"
locator: "Section 2.2, Eq. (1)"
uses: ["[[Edge-emitting hidden Markov model]]"]
review: draft
---

A **belief state** is an observer's probability distribution over the hidden states of a data-generating [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]], given the tokens the observer has seen. For a process with hidden states $\mathcal{S}$, a belief state is a row vector $q$ with one non-negative entry per hidden state, summing to one, so that it lives in the probability simplex $\Delta^{|\mathcal{S}|-1}$. After observing the tokens $u_0, u_1, \dots, u_N$ from the initial belief $q_\varnothing$, the belief state is

$$q = \frac{q_\varnothing\, T^{(u_0)} T^{(u_1)} \cdots T^{(u_N)}}{q_\varnothing\, T^{(u_0)} T^{(u_1)} \cdots T^{(u_N)} \mathbf{1}},$$

and it updates by Bayes' rule as each new token $u$ arrives,

$$q' = \frac{q\, T^{(u)}}{q\, T^{(u)} \mathbf{1}},$$

where $T^{(u)}$ is the token-labeled transition matrix of the process and $\mathbf{1}$ is the column vector of ones of appropriate dimension. The belief state carries more than the next-token prediction: it induces a probability density over all possible futures, and distinct belief states can share the same next-token distribution. The source writes the belief state as `$\boldsymbol{\eta}$`, which the wiki reserves for the learning rate, and the token as `$x$`, which it reserves for an input vector; here they are $q$ and $u$.

```quote
If the observer is in a belief state given by a probability distribution $\boldsymbol{\eta}$ (a row vector) over the hidden states of the data generating process, then the update rule for the new belief state $\boldsymbol{\eta}\textquoteright$ given that the observer sees a new token $x$ is:
```

> [!notation]
> - $q_\varnothing$ — the initial belief state, before any token is observed; for a stationary process it is the stationary distribution of the hidden states.
> - $q'$ — the belief state after one more token is observed.
> - $N$ — the number of tokens observed so far, in the formula for the belief state after a sequence.
> - $\varepsilon$ — the letter that names the $\varepsilon$-machine of computational mechanics, the minimal sufficient statistic of the process's past; it names no quantity of this wiki.
> - $\Delta^{|\mathcal{S}|-1}$ — the probability simplex over the $|\mathcal{S}|$ hidden states: the set of vectors with non-negative entries summing to one.

## Remarks

- The update rule is Bayes' rule on the joint probabilities of the [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]]: the numerator $q\, T^{(u)}$ has, in hidden state $j$, the probability of emitting $u$ and being in $j$ after the update, before normalisation.
- In the jargon of computational mechanics, the recurrent belief states of the mixed-state presentation are the causal states of the process's $\varepsilon$-machine ([[shai2024belief]], Section 4.1); the source writes the epsilon of that name with the spelling `\epsilon`, and $\varepsilon$ names no other quantity here.
- For a stationary process the optimal initial belief is the stationary distribution of the hidden states, $q_\varnothing$ the left-eigenvector of $\sum_u T^{(u)}$ for the eigenvalue $1$ ([[shai2024belief]], Section 2.2).