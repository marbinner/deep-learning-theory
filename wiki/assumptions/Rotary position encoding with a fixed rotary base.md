---
type: assumption
summary: "The model's attention uses the rotary position embedding with a fixed rotary base, the constant $c$ of the angles, as LLaMA and LLaMA2 do."
axis: architecture
source: "[[chen2023extending]]"
locator: "Section 2.1, Eq. (1)"
about: ["[[Positional encoding]]"]
review: draft
---

The model's attention uses the [[Rotary position embedding|rotary position embedding]] with a fixed rotary base $c$: the angle of the $j$-th pair of head coordinates is $\omega_j = c^{-2j/d_{\text{head}}}$ with $c$ the same at every position and at inference, $10000$ in the original form. The base is a hyperparameter of the encoding, not of the training: [[chen2023extending]] keeps it at $10000$ while it extends the context window, [[liu2023scaling]] varies it at fine-tuning between $500$ and $1000000$, and [[xiong2023effective]] raises it from $10000$ to $500000$ for the whole of its long-context continual pretraining. What the sources compare is what happens to extrapolation when this one condition of the encoding is changed.

> [!notation]
> - $c$ — the rotary base, the constant of the angles, $10000$ in the original form.
> - $\omega_j$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$.

## Remarks

- The condition restricts the architecture: it fixes which positional encoding the attention layers carry, and says nothing about the data, the target or the training.
- It does not say what the base is: the sources that vary it treat the base as a knob, and [[liu2023scaling]] states its theorems for a base that is fixed during fine-tuning, while the bound of [[xiong2023effective]] compares two embeddings at a fixed adjusted base and says nothing about training.
- The original rotary paper of Su et al. is not cited here; its arXiv record could not be opened (see the pull request description). The definition and the fixed base are quoted from [[chen2023extending]], which describes the encoding as the one LLaMA uses.