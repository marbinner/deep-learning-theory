---
type: assumption
summary: The transformer's input prompt lists every state as a one-hot feature, its discounted expected next feature, its reward, and a final query-state column.
axis: data
source: "[[wang2025towards]]"
locator: "Section 4, Eq. (8)"
review: draft
---

The input prompt $Z_0$ for the policy-evaluation task is built from a one-hot feature map $\psi$ on the finite state space $\mathcal{S}$. Its first columns enumerate all states $s_j$ of $\mathcal{S}$ as $\psi(s_j)$, their rows beneath list the discounted expected next features $\gamma\sum_{j}\mathsf{P}(s_j\mid s_i)\psi(s_j)$, and their bottom rows list the rewards $r(s_j)$. The final column holds the query state's feature $\psi(s_{\mathrm{query}})$ and zeros in the other blocks, so that the transformer reads out the value of the query state.

```quote
Let $n={\absolutevalue{\fS}}$ and $s_{0},s_{1},\dots,s_{n-1}$ be the states in $\mathcal{S}$.
We employ a one-hot feature function $\phi:\mathcal{S}\to\quantity{0, 1}^{n}$ that maps each state $s$ to an $n$-dimensional vector where the $n$-th dimension is one and zero everywhere else.
Using shorthands $\phi_{i}\doteq\phi(s_{i})$ and $R_{i+1}\doteq r(s_{i})$,
we redefine $Z_{0}$ as

$\displaystyle Z_{0}\doteq$
$\displaystyle\matrixquantity[\lx@physics@matrix\phi_0 & \dots& \phi_{n-1} & \phi_q \\
\gamma\sum_{j=0}^{n-1} \phi_j p(s_j \mid s_0) & \dots& \gamma\sum_{j=0}^{n-1} \phi_j p(s_j \mid s_{n-1}) & 0_{n\times 1} \\
R_1 & \dots& R_n & 0\endlx@physics@matrix]\in R^{(2n+1)\times(n+1)}.$

(8)

Now, the top $n$ rows of $Z_{0}$ are the enumerations of the states in $\mathcal{S}$, represented in one-hot encodings.
Rows $n$ to $2n$ are now expected next features w.r.t $p$, discounted by $\gamma$.
```

> [!notation]
> - $\mathcal{S}$ — the finite state space.
> - $s$ — a state of the Markov reward process.
> - $\psi$ — the one-hot feature map from states to $\mathbb{R}^{|\mathcal{S}|}$ (the source's $\mathbb{R}^n$ with $n=|\mathcal{S}|$); the source writes it `\phi`.
> - $\mathsf{P}$ — the transition probability of the Markov reward process; the source writes it `p`.
> - $r$ — the reward function.
> - $\gamma$ — the discount factor.
> - $Z_0$ — the input prompt of the transformer; the source writes it `Z_{0}`.

## Remarks

- The prompt construction is a condition on the data given to the transformer at evaluation time, not on how the transformer was pretrained.
- The source says in Section 7 that this enumeration is hard to realise in continuous-state environments; the prompt condition is stated for finite state spaces.
- The source uses the symbol `n` for the number of states; this note writes the number of states only in words because the wiki uses $n$ for the number of training examples.
