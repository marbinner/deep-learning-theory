---
type: definition
kind: object
summary: "A training set of token sequences in which each sequence is drawn from its own Markov chain, used to predict the next token from the prefix."
axis: [data, target]
source: "[[edelman2024evolution]]"
locator: "Section 2.1"
review: draft
---

Fix a number of states $k$. A **Markov chain sequence** is a sequence $z_1,\dots,z_T$ of tokens from the set $\{1,\dots,k\}$, drawn in two steps: a $k \times k$ row-stochastic transition matrix $P$ is drawn from a prior distribution, and then the sequence is drawn with $z_1$ from a distribution that may depend on $P$, and $z_i$ from the $z_{i-1}$-th row of $P$ for $i \ge 2$. **Markov chain sequence data** is a training set of such sequences, each drawn from its own transition matrix, used for next-token prediction: from the prefix $z_1,\dots,z_i$, predict $z_{i+1}$.

In the setting the source studies, each row of $P$ is drawn from a Dirichlet distribution with concentration parameters $\alpha_1,\dots,\alpha_k$, with $\alpha_j=1$ for all $j$ in the uniform case; $z_1$ is drawn from the stationary distribution of $P$; and $k$ is 2 or 3. The source writes the sequence length as `t` and the transition matrix as `\mathcal{P}`; here they are $T$ and $P$.

```quote
Formally, a sample is a Markov Chain with state space $S=\left\{1,\ldots,k\right\}$ and a transition matrix $\mathcal{P}$ randomly sampled from some prior distribution, with $x_{1}$ drawn from some other prior distribution (potentially dependent on $\mathcal{P}$), and the rest of $\bm{x}=\left(x_{1},\ldots,x_{t}\right)$ drawn from the Markov Chain. We primarily focus on the case where each row of the matrix is sampled from the Dirichlet distribution with concentration parameter $\bm{\alpha}$, i.e. $\mathcal{P}_{i,:}\sim\mathrm{Dir}(\bm{\alpha})$. [...] We draw the initial state $x_{1}$ from the stationary distribution $\bm{\pi}$ of the chain (which exists almost surely). We primarily consider the case where the number of states $k$ is 2 or 3.
```

> [!notation]
> - $P$ — the transition matrix of a Markov chain: its entry $P_{ij}$ is the probability of moving from state $i$ to state $j$.
> - $z_i$ — the token at position $i$ of a sequence.
> - $T$ — the length of a sequence: its number of tokens.
> - $\alpha_j$ — the concentration parameter of the Dirichlet prior for transitions into state $j$.

## Remarks

- The source also calls the task in-context learning of Markov chains, or ICL-MC. Each training sequence uses a fresh transition matrix, so the model cannot rely on a single global chain: it has to read the transitions of the sequence in its context.
- The source generalises the task to $n$-grams: the next token depends on the previous $n-1$ tokens, and each conditional distribution over the next token is drawn from a Dirichlet prior (Section 2.1 and Section 3.3).
- The source's state space is written `S`, its transition matrix `\mathcal{P}`, its tokens `x`, and its sequence length `t`; the wiki uses $P$, $z_i$ and $T$, because $x$ is an input vector and $t$ is training time.