---
type: result
summary: Transformers trained on algorithmic tasks with fresh data at every step show an extended loss plateau followed by a sharp drop to the optimal loss, and during the plateau their outputs repeat and their hidden states collapse.
rigor: empirical
provenance: published
source: "[[gopalani2025plateau]]"
locator: "Sections 2 to 5"
about: ["[[Abrupt transitions in training]]"]
unreported: [data, target, algorithm, initialization]
review: draft
---

Let a one-layer, one-head transformer with causal linear attention be trained on a sequence-completion task that draws a fresh batch of $256$ sequences at every step, with the next-token cross-entropy loss, the Adam optimizer, a constant learning rate of $10^{-4}$ and no weight decay. The following is observed on the moving-window-sum task with $n = 16$ and $q = 17$, and on a suite of other algorithmic tasks.

- The training and test loss stay stuck at a sub-optimal value for a significant number of steps and then drop sharply to the optimal value, with accuracy rising at the same time.
- During the plateau the model has already learned a partial solution: it predicts the tokens that correspond to the simpler part of the task, for example the first output token of the moving-window sum, which is a copy of the first input token.
- The outputs show a strong repetition bias: the frequency of consecutive repeated tokens grows from near zero to about $0.8$ within about $50$ steps, and the average pairwise cosine similarity of the hidden states at the output positions grows to about $0.95$.
- A measure of the attention map's progress towards the optimal pattern increases gradually from near $0$ to near $0.8$ during training, and already reaches a nontrivial value during the plateau, before the loss drops.
- Multiplying the attention scores of the optimal position pairs by a constant $\kappa > 1$ during training shortens the plateau and lowers the repetitions and the cosine similarity; $\kappa < 1$ does the opposite.

> [!notation]
> - $q$ — the modulus of the moving-window-sum task.
> - $\kappa$ — the constant by which the attention scores of the optimal position pairs are multiplied during training.
> - $\operatorname{SEP}$ — the separator token of the sequence.
> - $\operatorname{APM}$ — the attention progress measure of the source: the share of the attention scores on the position pairs of the optimal attention map.

```quote
Following the training procedure described above will result in a characteristic abrupt learning curve, where the training/test loss is stuck at some sub-optimal value for a significant number of steps, before suddenly and rapidly decreasing to its optimal value (Figure 2(a)). This drop in loss is accompanied by a similarly rapid increase in accuracy, indicating that the optimal solution is learned abruptly. [...] Figure 2(b) shows that the ${\operatorname{APM}}$ monotonically increases from near $0$ to near $0.8$ during training, and its increase is more gradual than the loss/accuracy dynamics. In particular, ${\operatorname{APM}}$ already increases to a nontrivial value during the loss plateau and before the sudden loss drop.
```

## Method

The main task is the moving-window-sum: sequences $x_1, \ldots, x_{16}, {\operatorname{SEP}}, y_1, \ldots, y_{16}$ with $y_1 = x_1$ and $y_i = (x_{i-1} + x_i) \bmod q$ for $i \geq 2$, inputs uniform in $\{1, \ldots, 16\}$ and $q = 17$. The model is one transformer layer with linear attention, a two-layer GELU MLP of expansion factor $4$, pre-LayerNorm and a linear readout; token and absolute positional embeddings are summed. Training draws a fresh batch at every step, so training and test losses coincide, and accuracy is evaluated over the output positions. The repetition frequency, the sequence entropy and the cosine similarity of the hidden states are defined in Sections 3 and 5, and the attention progress measure in Section 2. The suite of tasks includes multi-digit addition, prefix sum, permutation, histogram, reverse and copy (Appendix B), and the phenomena also appear with softmax attention, more layers and heads, other optimizers and hyperparameters (Appendices F and G), and in the early pre-training of Pythia and OLMo-2 (Section 6).

## Remarks

The paper measures the loss and accuracy of the model on fresh data, so there is no generalization gap to explain; the plateau is a phase of slow learning, not of memorisation. The paper does not predict when the drop happens, and the interventions show that the attention map shapes the plateau rather than derive it. The representation collapse it reports occurs after a few steps of training in shallow transformers with linear attention, and the paper distinguishes it from the rank collapse of deep softmax transformers at initialization.
