---
type: assumption
summary: Each training example is drawn independently from the data distribution and is visited once, so SGD is driven by fresh noise at every step.
axis: algorithm
source: "[[mei2018mean]]"
locator: "Section 1, One-pass assumption"
review: draft
---

**One-pass SGD** is the setting in which each training example is used at most once: the examples $(x_k,y_k)$ for $k\geq 1$ are independent draws from the data distribution $\mathcal{D}$, training visits them in that order, and no example is revisited. At step $k$ the parameters move by a stochastic gradient step on the loss of the single example $(x_k,y_k)$.

## Remarks

The assumption makes the sequence of examples a source of fresh noise at every step, so that the parameters of the $m$ neurons form an interacting particle system driven by independent noise. The source states that in large-scale applications each example is visited at most a few times, and that there is limited advantage in multiple passes ([[mei2018mean]], Section 1).

Rotskoff and Vanden-Eijnden also analyse an online setting, in which the training set can be redrawn at every step ([[rotskoff2022trainability]], Section 4). A finite training set used for several epochs is a different setting.