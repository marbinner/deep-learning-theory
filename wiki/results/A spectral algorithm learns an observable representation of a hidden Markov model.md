---
type: result
summary: "Under the HMM rank condition and independent observation triples, a spectral algorithm learns an observable representation whose sequence probabilities are accurate in L1 with polynomial sample complexity."
rigor: proved
kind: theorem
provenance: published
source: "[[hsu2012spectral]]"
locator: "Theorem 6"
assumes: ["[[Rank condition on a hidden Markov model]]", "[[Independent observation triples from a hidden Markov model]]"]
uses: ["[[Edge-emitting hidden Markov model]]"]
independent-of: [target, architecture, initialization, objective]
about: ["[[Learning a latent state machine]]"]
review: draft
---

Consider an [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] obeying the [[Rank condition on a hidden Markov model|rank condition]], with hidden-state set $\mathcal{S}$ of size $|\mathcal{S}|$, token alphabet $\mathcal{U}$, hidden-state transition matrix $P$, and observation matrix $M$. Given $n$ independent observation triples ([[Independent observation triples from a hidden Markov model]]), the spectral algorithm LearnHMM estimates empirical one-, two-, and three-observation probability tables, takes the rank-$|\mathcal{S}|$ left singular subspace of the empirical bigram matrix, and returns an observable representation of the model. There is a positive constant $C$ such that for every $\varepsilon,\delta\in(0,1)$, every sequence length $\tau\ge1$, and every corresponding $\varepsilon_{0}$, if

$$n\ge C\cdot\frac{\tau^{2}}{\varepsilon^{2}}\left(\frac{|\mathcal{S}|}{\sigma_{\min}(M)^{2}\sigma_{\min}(P_{2,1})^{4}}+\frac{|\mathcal{S}|\,n_{0}(\varepsilon_{0})}{\sigma_{\min}(M)^{2}\sigma_{\min}(P_{2,1})^{2}}\right)\log\frac{1}{\delta},$$

where $\varepsilon_{0}=\sigma_{\min}(M)\sigma_{\min}(P_{2,1})\varepsilon/(4\tau\sqrt{|\mathcal{S}|})$, then with probability at least $1-\delta$ the returned model satisfies

$$\sum_{u_{1},\ldots,u_{\tau}\in\mathcal{U}}\left|\mathbb{P}(U_{1:\tau}=u_{1:\tau})-\widehat{\mathbb{P}}(U_{1:\tau}=u_{1:\tau})\right|\le\varepsilon.$$

```quote
There exists a constant $C>0$ such that the following holds.
Pick any $0<\epsilon,\eta<1$ and $t\geq 1$,
and let $\varepsilon_{0}=\sigma_{m}(O)\sigma_{m}(P_{2,1})\epsilon/(4t\sqrt{m})$.
Assume the HMM obeys Condition 1, and

$$N\geq C\cdot\frac{t^{2}}{\epsilon^{2}}\cdot\left(\frac{m}{\sigma_{m}(O)^{2}\sigma_{m}(P_{2,1})^{4}}+\frac{m\cdot n_{0}(\varepsilon_{0})}{\sigma_{m}(O)^{2}\sigma_{m}(P_{2,1})^{2}}\right)\cdot\log\frac{1}{\eta}.$$

With probability at least $1-\eta$,
the model returned by the algorithm LearnHMM$(m,N)$ satisfies

$$\sum_{x_{1},\ldots,x_{t}}|\Pr[x_{1},\ldots,x_{t}]-\widehat{\Pr}[x_{1},\ldots,x_{t}]|\leq\epsilon.$$
```

> [!notation]
> - $\mathcal{S}$ — the finite set of hidden states of the model, of size $|\mathcal{S}|$.
> - $\mathcal{U}$ — the finite token alphabet.
> - $U_{1:\tau}$ — the sequence of tokens from time $1$ to time $\tau$; $u_{1:\tau}$ a value of it.
> - $\tau$ — sequence length (horizon) at which joint probabilities are evaluated.
> - $\varepsilon$ — additive error in $L_1$ for joint sequence probabilities.
> - $\delta$ — the allowed failure probability.
> - $C$ — a positive constant independent of the sample size and horizon.
> - $P$ — the hidden-state transition matrix of the model.
> - $M$ — the observation matrix of the model.
> - $P_{2,1}$ — the bigram probability matrix: its $(u,u')$ entry is the joint probability of observing token $u$ at time $2$ and token $u'$ at time $1$.
> - $\sigma_{\min}(\cdot)$ — the smallest singular value of a full-column-rank matrix, denoted $\sigma_m$ in the source where $m$ is the number of hidden states.
> - $n_0(\cdot)$ — the minimum number of observation symbols whose probabilities account for at least $1-\cdot$ of the total probability mass.
> - $\widehat{\mathbb{P}}$ — the sequence probability assigned by the learned model.

## Proof

[[hsu2012spectral]] proves Theorem 6 in Section 5.2 by bounding the concentration of the empirical one-, two-, and three-observation probability tables around their population values and propagating the resulting perturbation through the SVD and the formulas for the observable representation. The algorithm is given in Section 4.1 and the observable representation and its sufficient-statistic property in Lemmas 3 and 4.

## Remarks

- The theorem bounds joint sequence probabilities of all lengths, not only next-token conditional predictions; the source proves a separate conditional-probability bound under an additional positivity condition ([[hsu2012spectral]], Theorem 7).
- The representation returned by the algorithm is an observable linear representation with the same range as the observation matrix; it is not an estimate of the original hidden-state transition and observation matrices ([[hsu2012spectral]], Lemmas 2 and 3).
- The source notes that the rank condition excludes hidden states whose observation distribution is a mixture of others and that the stochasticity condition of Theorem 7 ensures conditional probabilities are defined for every token ([[hsu2012spectral]], Section 2.3 and Section 4.2.2).
