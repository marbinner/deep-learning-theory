---
type: paper
title: "Temperature check: theory and practice for training models with softmax-cross-entropy losses"
authors: [Atish Agarwala, Jeffrey Pennington, Yann N. Dauphin, Sam Schoenholz]
year: 2020
venue: arXiv preprint
arxiv: "2010.07344"
summary: Studies how the temperature of the softmax and the size of the logits at initialization set the speed and the regime of training under the cross-entropy loss, and finds that the temperature affects generalization.
review: draft
---

## What it shows

- For a network that stays close to its linearization, trained by gradient flow from a given start of the scaled logits, the inverse temperature $\beta$ and the learning rate $\eta$ enter the dynamics of the scaled logits only through the product $\eta\beta^2$, an effective learning rate (Section 2.2, Equation 5). The inverse temperature also sets that start, unless the initial logits are rescaled to undo it.
- With $\eta\beta^2$ fixed, a network with a smaller $\beta$ leaves the linearized regime earlier in its learning (Section 2.4).
- In image and text classification the test performance depends strongly on the temperature and only weakly on the size of the logits at initialization. The authors attribute this to the dynamics of training and not to the confidence of the trained model (Abstract, Section 3).

> [!notation]
> - $\beta$ — the inverse temperature: the number that multiplies the logits before the softmax.

## Limits

The theory is for the early part of training. The effective learning rate is exact for the linearized network only: the paper uses it to compare the start of nonlinear training, where the curves collapse at early times and separate later.
