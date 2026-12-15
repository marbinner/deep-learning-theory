---
type: definition
summary: "The least number of matched initial time derivatives that forces the limiting predictions on a fixed probe to agree to a chosen tolerance."
kind: quantity
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Fix the architecture, admissible initializations, training sample, objective and training rule, a probe $x'$ and tolerance $\varepsilon>0$. Assume the needed time derivatives exist and every trajectory considered has a limiting prediction on the probe. Optionally give an additional observation at initialization.

The **derivative order for predicting an unseen output** is the least nonnegative integer $q$ with the following property. For every pair of admissible starts with identical additional observations, if

$$\left.\frac{\mathrm{d}^h}{\mathrm{d}t^h}f_t(x)\right|_{t=0}
=\left.\frac{\mathrm{d}^h}{\mathrm{d}t^h}\tilde f_t(x)\right|_{t=0}
\quad\text{for every input }x\text{ and every }0\le h\le q,$$

then $|f_\infty(x')-\tilde f_\infty(x')|\le\varepsilon$. Order zero requires equality of the initial functions. Set the order to infinity if no finite $q$ works.

> [!notation]
> - $\varepsilon$, $q$, $h$ — tolerance, proposed order and index of a matched derivative.
> - $\tilde f_t$ — predictor for the second trajectory.

## Remarks

This is an exact observation problem. The observations give the derivatives of a single training run on every input. They need not include the parameters or the derivatives obtained by changing the training data. The probe is fixed independently of the starts.
