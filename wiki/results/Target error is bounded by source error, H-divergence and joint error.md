---
type: result
summary: With high probability over unlabeled samples from both domains, target error is at most source error, half the empirical symmetric-difference divergence, a finite-sample term and joint error.
rigor: proved
kind: theorem
provenance: published
source: "[[Ben-David et al. 2010]]"
locator: "Theorem 2"
assumes: ["[[Source and target domains]]", "[[Absolute-difference error on a domain]]", "[[Hypothesis class of VC dimension v]]"]
independent-of: [initialization, algorithm, regime]
uses: ["[[H-divergence]]", "[[Ideal joint hypothesis]]", "[[Population risk]]"]
quantity: ["[[Population risk]]"]
models: []
architectures: []
review: draft
---

Let the source and target domains be $(\mathcal{D}_0, g_0)$ and $(\mathcal{D}_1, g_1)$, and let $\mathcal{F}$ be a hypothesis class of VC dimension $v$ of binary classifiers. Let $U_0$ and $U_1$ be unlabeled samples of $n$ inputs each, drawn independently from $\mathcal{D}_0$ and $\mathcal{D}_1$. Then for every $\delta \in (0, 1)$, with probability at least $1 - \delta$ over the draw of the samples, every hypothesis $h \in \mathcal{F}$ satisfies

$$R_1(h) \le R_0(h) + \tfrac{1}{2} \hat{\Delta}_{\mathcal{F} \Delta \mathcal{F}}(U_0, U_1) + 4 \sqrt{\frac{2 v \log(2n) + \log(2/\delta)}{n}} + \omega ,$$

where $\hat{\Delta}_{\mathcal{F} \Delta \mathcal{F}}(U_0, U_1)$ is the empirical symmetric-difference divergence of the two samples and $\omega$ is the combined error of the [[Ideal joint hypothesis|ideal joint hypothesis]].

```quote
Let $H$ be a hypothesis space of VC dimension $d$. If $U_S$, $U_T$ are unlabeled samples of size $m'$ each, drawn from $D_S$ and $D_T$ respectively, then for any $\delta \in (0, 1)$, with probability at least $1 - \delta$ (over the choice of the samples), for every $h \in H$: $\epsilon_T(h) \le \epsilon_S(h) + \frac{1}{2} \hat{d}_{\mathcal{H}\Delta\mathcal{H}}(U_S, U_T) + 4 \sqrt{\frac{2d \log(2m') + \log(2/\delta)}{m'}} + \lambda$.
```

> [!notation]
> - $\delta$ — the failure probability of the bound: it holds with probability at least $1 - \delta$.
> - $U$ — an unlabeled sample from a domain: $U_0$ from the source and $U_1$ from the target.

## Proof

In the source (Section 4.2, proof of Theorem 2), by the triangle inequality for classification error and Lemma 3 of the source:

$$R_1(h) \le R_1(h^\star) + R_1(h, h^\star) \le R_1(h^\star) + R_0(h, h^\star) + \bigl\lvert R_1(h, h^\star) - R_0(h, h^\star) \bigr\rvert \le R_1(h^\star) + R_0(h, h^\star) + \tfrac{1}{2}\Delta_{\mathcal{F}\Delta\mathcal{F}}(\mathcal{D}_0, \mathcal{D}_1),$$

and adding and subtracting $R_0(h^\star)$ gives $R_1(h) \le R_1(h^\star) + R_0(h) + R_0(h^\star) + \tfrac{1}{2}\Delta_{\mathcal{F}\Delta\mathcal{F}}(\mathcal{D}_0,\mathcal{D}_1) = R_0(h) + \tfrac{1}{2}\Delta_{\mathcal{F}\Delta\mathcal{F}}(\mathcal{D}_0,\mathcal{D}_1) + \omega$. Lemma 1 of the source bounds the empirical divergence for a class whose symmetric difference has VC dimension at most $2v$, which gives the finite-sample term.

## Remarks

- The source writes the class as `H`, the divergences as `d_H` and `d_{H Delta H}`, the VC dimension as `d`, the unlabeled sample size as `m'`, and the parameters as `epsilon_S`, `epsilon_T` and `lambda`; this note uses $\mathcal{F}$, $\Delta$, $v$, $n$ and $R_0, R_1, \omega$ as the wiki does.
- The bound is relative to $\omega$: when the ideal joint hypothesis has a large combined error, the inequality does not make the target error small. The source says that when the combined error is large no classifier performs well on both domains.
- The source's proof first bounds the population divergence and then applies its Lemma 1; the theorem as stated above is the empirical bound the source states.
