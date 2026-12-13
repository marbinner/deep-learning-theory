---
type: result
summary: In in-context nonparametric regression on Besov balls, the empirical risk minimizer over a constructed softmax transformer class reaches the minimax rate up to logarithmic factors.
rigor: proved
kind: theorem
provenance: published
source: "[[anato2026softmax]]"
locator: "Theorem 3.1 and Corollary 3.2"
assumes: ["[[Target in a Besov ball on the unit interval]]", "[[Inputs on the unit interval with a smooth design density]]", "[[Gaussian label noise]]", "[[Tasks drawn independently from a task distribution with one prompt at test time]]"]
independent-of: [objective]
uses: ["[[Empirical risk minimization]]"]
shows: ["[[In-context learning (definition)]]"]
quantity: ["[[Population risk]]"]
architectures: ["[[Transformers]]"]
about: ["[[In-context learning of function classes]]"]
review: draft
---

Let $N$ be the number of in-context observations of one task and let $\hat f_{\mathrm{ERM}}$ be an [[Empirical risk minimization|empirical risk minimizer]] over the class $\mathsf{F}_N$ of the source — the class of clipped ten-block softmax transformers with embedding dimension $d_e = 2M_{\mathsf{p}} + 6$, $M_{\mathsf{p}} = \Theta(\log N)$ heads, feed-forward width between two constants times $N^{3/2}\bigl(\log(\mathrm{e}N)\bigr)^{2}$, activation clip of order $N$, weight bound of order $N^6$, and responses clipped at level $B_f + \sigma \sqrt{6 \log(\mathrm{e}N)}$. Suppose the setting of [[Tasks drawn independently from a task distribution with one prompt at test time]] holds: the target of each task lies in the Besov ball [[Target in a Besov ball on the unit interval]], the inputs come from a design on $[0,1]$ whose density is twice continuously differentiable and bounded above and below ([[Inputs on the unit interval with a smooth design density]]), the noise is Gaussian with standard deviation $\sigma > 0$ ([[Gaussian label noise]]), and the smoothness index satisfies $s > (1/\mathsf{p} - 1/2)_{+}$. Let the transformer be pretrained on $T \ge N$ tasks. Then there are $N_0 \ge 3$ and a constant $C_{\mathrm{main}}$ such that for every $N \ge N_0$ the risk of the empirical risk minimizer obeys

$$\overline{R}\bigl(\hat f_{\mathrm{ERM}}\bigr) \le C_{\mathrm{main}} \left[\left(\frac{\log N}{N}\right)^{\frac{2s}{2s+1}} + \frac{N^{3/2}(\log N)^{3}\log T}{T}\right].$$

The first term is the estimation error from the $N$ context observations, at the minimax rate for the Besov ball up to the logarithmic factor $(\log N)^{2s/(2s+1)}$; the second is the cost of learning the shared rule from $T$ tasks. If in addition $T \ge N^{5/2}(\log N)^{5}$ tasks (Corollary 3.2), the pretraining cost vanishes and the bound is the estimation error alone:

$$\overline{R}\bigl(\hat f_{\mathrm{ERM}}\bigr) \le 2 C_{\mathrm{main}} \left(\frac{\log N}{N}\right)^{\frac{2s}{2s+1}},$$

for every $\mathsf{p} \ge 1$, including the heterogeneous regime $\mathsf{p} \in [1,2)$ that the earlier in-context nonparametric analysis did not cover.

> [!notation]
> - $N$ — the number of in-context observations of one task, the context length. The wiki's $n$ counts training examples; here the pretraining sample is indexed by $T$.
> - $T$ — the number of training tasks the transformer is pretrained on.
> - $\mathsf{F}_N$ — the class of clipped transformer maps of the sizes listed, on prompts of $N$ observations. The source writes it with the script letter for the function class.
> - $M_{\mathsf{p}}$ — the number of bandwidth tokens and of attention heads of the constructed transformer, $\Theta(\log N)$. The source writes it `M_\rho`.
> - $\hat f_{\mathrm{ERM}}$ — the empirical risk minimizer over the class $\mathsf{F}_N$ on the pretraining sample.
> - $\overline{R}$ — the risk of the estimator: the expected squared error at a fresh query point, over the pretraining tasks and the test task.
> - $C_{\mathrm{main}}$ — the constant of the bound; it depends on the Besov indices, the radii, the noise level and the design bounds, but not on $N$ or $T$.
> - $c$ — a positive constant that may change from line to line, as in the source.
> - $e$ — the subscript of the embedding dimension $d_e$ of the constructed transformer, the letter the source writes; it is not the base of the natural logarithm, which this wiki writes $\mathrm{e}$.

```quote
#### Theorem 3.1 (Risk of in-context Transformer ERM) .

Suppose $\sigma_{\xi}>0$ and $T\geq N$.
Fix constants $a>1$ and $C_{\min}\geq 1$.
Let $\mathcal{F}_{N}=\mathcal{F}(d_{e},d_{\mathrm{ff}},L,M,B_{\theta},R_{\mathrm{act}},B)$ be the Transformer class, whose parameters satisfy [...]

The
clipping level is $B_{Y}=B_{f}+\sigma_{\xi}\sqrt{6\log(\mathrm{e}N)}$.
Then, there exist $N_{0}\geq 3$ and $C_{\mathrm{main}}>0$ such that for every $N\geq N_{0}$,

$\displaystyle\overline{R}\big(\hat{f}_{\mathrm{ERM}}\big)$

$\displaystyle\quad\leq C_{\mathrm{main}}\left[\left(\frac{\log N}{N}\right)^{\frac{2s}{2s+1}}+\frac{N^{3/2}(\log N)^{3}\log T}{T}\right].$

[...]

#### Corollary 3.2 .

In the setup of Theorem 3.1, if $T\geq N^{5/2}(\log N)^{5}$, then

$$\overline{R}\big(\hat{f}_{\mathrm{ERM}}\big)\leq 2C_{\mathrm{main}}\left(\frac{\log N}{N}\right)^{\frac{2s}{2s+1}}.$$

[...]
```

## Proof

In the source, Section 4 and Appendix D: the constructed transformer approximates a Lepski-type spatially adaptive kernel estimator, whose mean squared error over the Besov ball is of order $N^{-1}$ (Theorem D.15), and a covering-number bound on the parameter count of the class (Proposition 4.2) turns the approximation into a pretraining guarantee through a standard oracle argument.

## Remarks

- The bound is on the empirical risk minimizer over a class whose sizes are prescribed by the proof; it says nothing about gradient-based pretraining, and the source says so (Section 6). The two conditions on the pretraining budget are the paper's own: Theorem 3.1 needs $T \ge N$ tasks, and the simplified rate of Corollary 3.2 needs $T \ge N^{5/2}(\log N)^{5}$; the paper's conclusion states the guarantee "under the stated assumptions and with sufficiently many pretraining tasks" (Section 6).
- The rate holds up to the logarithmic factor $(\log N)^{2s/(2s+1)}$; [[No in-context rule beats the minimax rate over Besov balls]] shows no rule does better than $N^{-2s/(2s+1)}$ up to a constant, so the rate is optimal up to that factor.
- The clipping level of the responses, $B_f + \sigma \sqrt{6 \log(\mathrm{e} N)}$, and the activation clip of order $N$ are part of the construction: Remark 2.7 of the source says the activation clip is large enough to leave the constructed computations unchanged.
- The transformer reads the prompt through a fixed embedding with $N$ data tokens, $M_{\mathsf{p}}$ bandwidth tokens and one auxiliary token; the bandwidth tokens let the network select a kernel bandwidth from the responses, which is what the affine rules of [[Clipped affine-in-response rules are rate-suboptimal in heterogeneous in-context regression]] cannot do.