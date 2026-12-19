---
type: result
summary: For one linear self-attention layer trained on multiclass in-context classification tasks, gradient descent with a small constant step on the cross-entropy loss converges in direction to the multiclass attention max-margin solution.
rigor: proved
kind: theorem
provenance: published
source: "[[yoon2026transformers]]"
locator: "Theorem B.3"
assumes: ["[[Realizable multiclass in-context tasks]]", "[[Multiplier-matching vector for the max-margin problem]]", "[[Small constant learning rate]]", "[[No explicit regularization]]", "[[Infinite training time]]"]
independent-of: ["initialization"]
uses: ["[[Cross-entropy loss]]", "[[Maximum-margin classifier]]", "[[Implicit bias]]"]
shows: ["[[Implicit bias]]"]
models: ["[[Linear attention model]]"]
architectures: ["[[Transformers]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias beyond homogeneous models]]"]
review: draft
---

Train [[One self-attention layer with a fixed linear head|one self-attention layer with a fixed linear head]] on $\mathrm{N}$ [[Spectral in-context classification task|multiclass in-context classification tasks]] drawn [[Balanced class sizes|balanced]] from the training spectrum, by [[Gradient descent (definition)|gradient descent]] with a small constant step on the mean cross-entropy loss, with no penalty on the parameters. Suppose the tasks are [[Realizable multiclass in-context tasks|realizable]] and the multipliers of their [[Maximum-margin classifier|max-margin problem]] are matched by a single vector ([[Multiplier-matching vector for the max-margin problem|Assumption B.2]]). Then the iterates $A(t+1) = A(t) - \eta \nabla \mathrm{L}(A(t))$ converge in direction to the solution of the multiclass attention max-margin problem: the matrix of smallest squared Frobenius norm whose score of the true class of every training task exceeds the score of every other class by at least one,

$$\min_K \lVert K \rVert_{\mathrm{F}}^2 \quad \text{subject to} \quad \hat{\mu}_{\tau,k^\star_\tau}^\top A u^{(\mathrm{q})}_\tau - \hat{\mu}_{\tau,k}^\top A u^{(\mathrm{q})}_\tau \ge 1 \quad \text{for every task } \tau \text{ and every class } k \ne k^\star_\tau .$$

Convergence in direction means that the normalized iterates approach the normalized solution; the statement is about the limit of training, not about a finite number of steps.

```quote
Under Assumption B.1 and B.2, and with a sufficiently small step size $\eta$, the gradient descent iterates $\bm{W}(t+1)=\bm{W}(t)-\eta\nabla\mathcal{L}(\bm{W}(t))$ converge in direction to the max-margin solution: [...] $\displaystyle\Leftrightarrow\arg\min\limits_{\bm{W}}\|\bm{W}\|^{2}_{F}~\text{s.t.}~\forall\tau,\forall k\neq k^{\star}_{\tau}:\hat{\bm{\mu}}_{\tau,k^{\star}_{\tau}}^{\top}\bm{W}\bm{x}^{(N+1)}_{\tau}-\hat{\bm{\mu}}_{\tau,k}^{\top}\bm{W}\bm{x}^{(N+1)}_{\tau}\geq 1.$
```

> [!notation]
> - $A(t)$ — the trained key-query matrix after $t$ steps of [[Gradient descent (definition)|gradient descent]]; $\eta$ — the step size; the source writes it `W`.
> - $\mathrm{L}$ — the mean cross-entropy loss on the query labels of the training tasks; the source writes it `L` and the wiki writes the training objective `$\mathcal{L}$`.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.
> - $\hat{\mu}_{\tau,k}$ — the signal vector of class $k$ in training task $\tau$.
> - $u^{(\mathrm{q})}_\tau$ — the query input of training task $\tau$; the source writes it `${\bm{x}^{(N+1)}_{\tau}}`.
> - $\mathrm{N}$ — the number of training tasks; $\tau$ — the index of a training task; $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm.

## Proof

The source proves it in Appendix B: it shows that the residual between the vectorized iterate and the vectorized max-margin solution, minus a logarithmic term in the max-margin direction and the matching vector, stays bounded, which gives convergence in direction.

## Remarks

- The source writes the key-query matrix `W`, the max-margin solution `W_MM` and the loss `L`; the statement here writes the matrix $A$, since `$W$` and `$K$` name a weight matrix and a kernel throughout the wiki, and the loss $\mathrm{L}$, since `$\mathcal{L}$` names the training objective there; it writes the number of training tasks $\mathrm{N}$ where the source writes `B`.
- The result is the implicit bias statement of [[yoon2026transformers]]: it is what the generalization results of the paper read off, and it is the multiclass, in-context analogue of [[Gradient descent on separable data converges to the maximum-margin direction]] for binary classification, and of the attention max-margin result of [[vasudeva2024implicit]], which trains a softmax self-attention layer with a linear decoder in binary classification.
- Both conditions are the standard ones of the implicit bias literature, and the second is verified only numerically here (Appendix B.1.1 of the source); no existence theorem is stated for this model. The first holds with high probability under the data assumptions of the paper, for $W_\star = I_d$.
- On [[Implicit bias beyond homogeneous models]]: for a one-layer linear self-attention layer with a fixed value block trained by small-constant-step gradient descent with no explicit regularization on realizable multiclass in-context tasks with a multiplier-matching vector, the key-query matrix $A(t)$ converges in direction to the multiclass attention max-margin solution, the matrix of smallest squared Frobenius norm whose score of the true class of every training task beats every other class by at least one.