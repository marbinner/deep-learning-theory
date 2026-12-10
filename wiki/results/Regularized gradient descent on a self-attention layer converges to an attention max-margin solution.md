---
type: result
summary: "For a one-layer self-attention layer with a linear head on separable data, the regularized path of the attention matrix converges in direction to the max-margin solution of an attention support vector machine"
rigor: proved
kind: theorem
provenance: published
source: "[[tarzanagh2023transformers]]"
locator: "Theorem 2"
assumes: ["[[Strictly decreasing loss with a bounded Lipschitz derivative]]", "[[Regularized path]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Implicit bias]]", "[[Maximum-margin classifier]]", "[[Attention support vector machine problem]]"]
shows: ["[[Implicit bias]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Consider a one-layer self-attention or cross-attention layer on a sequence of tokens, with a fixed linear prediction head, under the loss condition [[Strictly decreasing loss with a bounded Lipschitz derivative]], trained on data whose optimal tokens are unique and whose [[Attention support vector machine problem]] (Att-SVM) is feasible: the problem that separates the pre-softmax key-query logits of the optimal token of each sequence — the token with the largest head score under the untrained head — from those of the other tokens of that sequence, by a margin of one. Let the regularized path be the curve of the minimizers of the training loss within a norm bound $R$, as $R$ grows. Then, by Theorem 2 of the source, the two parameterizations have different biases:

- when the attention matrix $\mathrm{Att}$ is trained directly, the regularized path converges in direction to $\hat W$, the solution of (Att-SVM) with the Frobenius norm objective, and
- when the key-query pair is trained, with $\mathrm{Att} = \mathrm{Key}\,\mathrm{Qry}^\top$ of width $m$, the regularized path converges in direction to the solution of (Att-SVM) with the nuclear norm objective on $\mathrm{Att}$ and the rank constraint that $\mathrm{Att}$ has rank at most $m$, a low-rank bias: by Lemma 1 any optimal solution has rank at most the number of sequences, a guarantee that holds whenever $n \le m$, and when the factorization is at least as wide as the dimension ($m \ge d$) the rank constraint drops and the problem is the convex nuclear-norm problem.

The paper's discussion motivates the problem by the observation that, if minimizing the training loss involves choosing the optimal token, the softmax similarities should converge to a one-hot vector on it; the theorem-level statement of what the loss tends to is Lemma 2, that the optimal tokens minimize the training risk.

> [!notation]
> - $\mathrm{opt}_i$ — the optimal token of sequence $i$: the token with the largest score.
> - $\hat W$ — the solution of (Att-SVM) with the Frobenius norm objective.
> - $\mathrm{Att}$ — the attention matrix of the layer.

```quote
Theorem 2. Suppose Assumptions A holds, optimal indices $(\texttt{opt}_{i})_{i=1}^{n}$ are unique, and (Att-SVM) is feasible. [...] $\bm{W}$-parameterization has Frobenius norm bias: $\underset{R\rightarrow\infty}{\lim}\frac{{\bm{\bar{W}}}_{R}}{R}=\frac{\bm{W}^{\textsl{mm}}}{\|{\bm{W}^{\textsl{mm}}}\|_{F}}$. [...] $({\bm{K}},{\bm{Q}})$-parameterization has nuclear norm bias: $\underset{R\rightarrow\infty}{\lim}\texttt{dist}\left(\frac{{\bm{\bar{K}}}_{R}{\bm{\bar{Q}}}_{R}^{\top}}{R},\frac{{\cal{W}}^{\textsl{mm}}_{\star}}{C_{\star}}\right)=0$.
```

## Proof

In the source, Theorem 2, proved by a regularized-path analysis of the attention layer. The paper states that the result extends to sequences with several optimal tokens each (Theorem 9 of its appendix).

## Remarks

- The result is about the regularized path; the paper states that the regularized path captures the global geometry and cannot describe gradient descent towards locally-optimal directions, which Sections 4 and 5 of the source treat separately.
- The head is fixed and linear: the paper states that training the head jointly can drive the loss to zero without any insight into the attention mechanism, so the analysis optimizes the attention weights alone.
- The data are separable in the token-separation sense of the source, and the optimal tokens must be unique, which the paper notes holds for almost all datasets once the features are slightly perturbed.