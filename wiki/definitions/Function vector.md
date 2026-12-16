---
type: definition
kind: object
axis: algorithm
summary: "A vector in a transformer's residual stream, the sum of the task-conditioned mean outputs of a small set of attention heads, which triggers the demonstrated task when added to a hidden state."
source: "[[todd2024function]]"
locator: "Section 2.3, Eqs. (2) and (5)"
review: draft
---

For a task $\tau$, let $P_\tau$ be its set of in-context prompts and let $a_{lj}$ be the output of attention head $j$ of layer $l$, written in the residual stream space of dimension $d_{\mathrm{model}}$ ([[Residual stream]]). The task-conditioned mean output of the head is

$$\bar a^{\tau}_{lj} = \frac{1}{\lvert P_\tau\rvert} \sum_{q \in P_\tau} a_{lj}(q),$$

evaluated at the last token position of each prompt. Let $\mathcal{A}$ be the set of attention heads whose mean output has the largest average [[Indirect effect of a mediator|indirect effect]] across tasks, measured by replacing the head's activation on prompts with shuffled labels by its task-conditioned mean (Section 2.3). The **function vector** of task $\tau$ is

$$v_\tau = \sum_{(l,j) \in \mathcal{A}} \bar a^{\tau}_{lj}.$$

It lies in the residual stream space. Adding it during a forward pass replaces the hidden state $\varrho^{(l)}$ at layer $l$ and the last token position by $\varrho^{(l)} + v_\tau$.

```quote
Formally, for each attention head $a_{\ell j}$ and task dataset $P_{t}$, we take the mean of task-conditioned activations $\bar{a}^{t}_{\ell j}$ as

$\displaystyle\bar{a}^{t}_{\ell j}=\frac{1}{|P_{t}|}\sum_{p_{i}^{t}\in P_{t}}a_{\ell j}(p_{i}^{t}).$

(2)

[...]

Due to their high causal influence across many tasks (see Appendix G for breakouts by task), we hypothesize that this small set of heads is responsible for transporting information identifying the demonstrated ICL task.
We can represent the contribution of $\mathcal{A}$ as a single vector by taking the sum of their average outputs, over a task, which we call a function vector (FV) for task $t$:

$\displaystyle v_{t}=\sum_{a_{\ell j}\in\mathcal{A}}\bar{a}_{\ell j}^{t}$

(5)

We can then test the causal effect of an FV by adding it to hidden states at any layer $\ell$ as the model resolves a prompt and measuring its performance in executing the task (Appendix B).
```

> [!notation]
> - $\tau$ — a task in the set of in-context learning tasks.
> - $P$ — a set of in-context prompts that demonstrate one task.
> - $q$ — one prompt.
> - $a_{lj}$ — the output of attention head $j$ of layer $l$, as a vector in the residual stream space.
> - $\bar a^\tau_{lj}$ — the mean of $a_{lj}$ over the prompts of task $\tau$, evaluated at the last token position.
> - $\mathcal{A}$ — the set of attention heads with the largest average indirect effect across tasks.
> - $v_\tau$ — the function vector of task $\tau$.

## Remarks

The source writes a task as `t`, layer as `\ell`, the hidden state as `\mathbf{h}_\ell` with dimension `d`, and the task-conditioned mean as `\bar{a}^{t}_{\ell j}`; this note writes $\tau$, $l$, $\varrho^{(l)}$ with $d_{\mathrm{model}}$, and $\bar a^{\tau}_{lj}$, because $t$ is training time, $d$ is the input dimension and $p$ the number of parameters in this wiki's notation. The source's $a_{\ell j}$ is the output of the head projected back into the residual stream, so that the layer's attention contribution is the sum of the $a_{\ell j}$ over heads (Appendix B).

The set $\mathcal{A}$ is selected from all heads by average indirect effect over a collection of tasks the model can perform in context; the source uses ten heads for GPT-J and 20 for Llama 2 7B, 50 for Llama 2 13B and GPT-NeoX, and 100 for Llama 2 70B (Section 2.3 and Appendix C). This is not the weight-space [[Task vector]] of [[Task arithmetic and model merging]], nor the hidden-state [[In-context task vector]] of [[hendel2023incontext]], which is extracted from one token at one layer without summing heads.
