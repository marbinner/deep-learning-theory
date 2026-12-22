---
type: definition
kind: quantity
summary: "On a random token sequence repeated twice, the average attention that a head pays from a token of the second copy to the token that followed it in the first copy."
source: "[[aoyama2026predicting]]"
locator: "Section 3.1, Equation 1"
uses: ["[[Induction head]]"]
review: draft
---

Take a random sequence of $N$ tokens and write it twice in a row. The **prefix-matching score** of an attention head is

$$\mathrm{PM}=\frac1N\sum_{s=N+1}^{2N}A_{s,\,s-N+1},$$

the average attention that a position $s$ of the second copy pays to the token that came right after the same token in the first copy. An ideal [[Induction head|induction head]] has score one.

```quote
Given a random sequence of tokens $\mathbf{x}$ repeated twice, PS of a head $h$ at layer $l$ is its average attention from the source token $x_{i}$ to the next token of its previous occurrence:
```

> [!notation]
> - $N$ — the length of the random sequence, before it is repeated.
> - $s$ — a position in the second copy.
> - $\tau$ — a position that the head attends to.
> - $A_{s,\tau}$ — the attention weight that the head gives to position $\tau$ when it reads position $s$.
> - $\mathrm{PM}$ — the prefix-matching score.

## Remarks

- The source follows Olsson et al. and uses sequences of at most 50 tokens, shorter when the context of the model is short.
- The score reads attention only. It does not show that the head copies the token it attends to. The source also reports a score of the head's effect on the logits and the accuracy of the predictions, which change at about the same time, the accuracy slightly later (Section 4, Figure 1).
- With a very short context the score can be high by chance. In the source a context of 4, 8 or 16 tokens gave no score above that of random attention (Appendix A).
