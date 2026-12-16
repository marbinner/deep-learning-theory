---
type: assumption
axis: algorithm
summary: "A trained linear probe direction is added to or subtracted from the top weight rows most aligned with it in the feedforward blocks of a reasoning model."
source: "[[abdelnabi2025hawthorne]]"
locator: "Section 3.4"
review: draft
---

> [!notation]
> - $\alpha$ — the scalar steering coefficient added to each selected weight row.

The steering method modifies model parameters using the rows of the feedforward weight matrix $W_1$ most aligned by cosine similarity with the trained probe direction $m^l_{\mathrm{pos}}$, adding $\alpha m^l_{\mathrm{pos}}$ to each selected row. A positive $\alpha$ amplifies test-awareness reasoning and a negative $\alpha$ suppresses it.

```quote
We steer the model’s behavior by modifying its parameters based on the trained probes. To this end, we extend Wang et al. (2025) to reasoning models, where we find regions of the models that are highly aligned with $m^{l}_{\text{pos}}$ and we modulate them by adding or subtracting $m^{l}_{\text{pos}}$ in order to increase or decrease test awareness, respectively.
```

## Remarks

- The method selects the top $K=800$ rows across all layers most aligned with the probe direction and uses $\alpha<0.07$ for awareness and $\alpha>-0.35$ for unawareness (Section 3.4).
- The paper contrasts this with appending an explicit prompt telling the model it is in a test; on QwQ the explicit prompt has little effect while steering produces larger shifts (Section 4.5).
