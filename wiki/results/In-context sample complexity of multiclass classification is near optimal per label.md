---
type: result
summary: A linear self-attention model trained on multiclass in-context classification tasks needs, per class in the test prompt, a number of examples that matches the information-theoretic lower bound up to logarithmic factors.
rigor: proved
kind: theorem
provenance: published
source: "[[yoon2026transformers]]"
locator: "Corollary 3.2"
assumes: ["[[Realizable multiclass in-context tasks]]", "[[Multiplier-matching vector for the max-margin problem]]", "[[One self-attention layer with a fixed linear head]]", "[[Balanced class sizes]]"]
independent-of: ["initialization", "regime"]
uses: ["[[Cross-entropy loss]]", "[[Spectral in-context classification task]]", "[[Stable rank of a matrix]]"]
shows: ["[[In-context learning]]"]
models: ["[[Linear attention model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Under the conditions of [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1 of [[yoon2026transformers]]]], fix a target error $\varepsilon \in (0, 1/2)$. There is an absolute constant $\mathrm{C} > 0$ such that, if the number of training tasks obeys $\mathrm{N} \ge \mathrm{C} d$ and the test spectrum $\mathrm{L}$ satisfies

$$\mathrm{sr}(\mathrm{L}) \ge \mathrm{C} \max\Big\{\sqrt{K \log \tfrac{K}{\varepsilon}},\ \tfrac{\mathrm{Q} K}{\sqrt{d}} \log \tfrac{K}{\varepsilon}\Big\}, \qquad \frac{\lambda_1\,\mathrm{sr}(\mathrm{L})}{\mathrm{Q} K} \ge \mathrm{C} \log \tfrac{K}{\varepsilon},$$

then the number of examples per class $s$ in a balanced test prompt that obeys

$$s \ge \mathrm{C} \frac{d\,\mathrm{Q}^2 K^2}{\lVert \mathrm{L} \rVert_{\mathrm{F}}^4} \log^2 \frac{K}{\varepsilon}$$

ensures that, with probability at least $1 - 6\delta$ over the training data, the learned [[Maximum-margin classifier|max-margin classifier]] has test misclassification probability at most $\varepsilon$. Here $\mathrm{Q}$ and $\lambda_1$ are as in that theorem. When $\mathrm{N} = \Omega(d)$, the quantity $\mathrm{Q}$ grows at most polylogarithmically, so the sufficient stable-rank threshold is $\mathrm{sr}(\mathrm{L}) = \tilde{\Omega}(\sqrt{K})$ for a fixed target error and the sufficient per-class count is $s = \tilde{\Omega}(d K^2 / \lVert \mathrm{L} \rVert_{\mathrm{F}}^4)$. In the regime covered by the signal-to-noise lower bound of Appendix A of the source, this matches the necessary number of examples per class up to logarithmic factors.

```quote
Under the assumptions of Theorem 3.1, fix $\epsilon\in(0,1/2)$. There exists an absolute constant $C>0$ such that, if $B\geq Cd$ and [...] $\displaystyle\sr(\bm{\Lambda})\geq C\max\left\{\sqrt{K\log\frac{K}{\epsilon}},\frac{\xi K}{\sqrt{d}}\log\frac{K}{\epsilon}\right\},\quad\frac{\lambda_{1}\sr(\bm{\Lambda})}{\xi K}\geq C\log\frac{K}{\epsilon},$ [...] ensures that, with probability at least $1-6\delta$ over the training data, the learned max-margin classifier has test misclassification probability at most $\varepsilon$. [...] In the regime covered by the SNR-based lower bound in Appendix A, this sufficient scaling matches the necessary number of examples per class up to logarithmic factors. The resulting guarantee therefore establishes nearly optimal in-context sample complexity in this regime, extending the binary classification result of Magen and Vardi (2025) to the multiclass setting.
```

> [!notation]
> - $\mathrm{sr}$ — the [[Stable rank of a matrix|stable rank]] of the test spectrum $\mathrm{L}$; $\lambda_1$ — its largest singular value; $\lVert \mathrm{L} \rVert_{\mathrm{F}}$ — its Frobenius norm.
> - $\mathrm{Q}$ — the quantity of [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1]]; $\mathrm{C}$ — an absolute constant.
> - $s$ — the number of test examples per class in the balanced prompt; $K$ — the number of classes; $d$ — the input dimension.
> - $\mathrm{N}$ — the number of training tasks; $\delta$ — the confidence parameter.
> - $\varepsilon$ — the target test error; the source writes it `\epsilon`.

## Proof

The source derives it from [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1]]: it reads off the conditions under which the bound of that theorem is at most $\varepsilon$, and compares the resulting per-class count with the lower bound of Proposition A.2, which its Lemma A.1 bounds the separation of the class centers by.

## Remarks

- The source writes the number of training tasks `B`, the per-class count `S`, the target error `\epsilon` and the constant `C`; the statement here writes $\mathrm{N}$, $s$, $\varepsilon$ and $\mathrm{C}$, because `B` and `S` are taken or misleading elsewhere in the wiki.
- The lower bound it is compared with is Proposition A.2 of [[yoon2026transformers]], which its Lemma A.1 obtains by bounding the separation of the class centers by the Frobenius norm of the test spectrum; the comparison is up to logarithmic factors and only in the regime the lower bound covers.
- The corollary allows the test class centers to be more anisotropic than the training assumptions permit: the sufficient stable-rank threshold $\tilde{\Omega}(\sqrt{K})$ is smaller than the training requirement $\mathrm{sr}(\mathrm{P}) = \Theta(K)$ of Assumption 2.2, provided the signal-strength and per-class-count conditions also hold.