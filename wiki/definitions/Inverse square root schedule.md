---
type: definition
kind: procedure
family: schedule
summary: "The rule that raises the learning rate linearly over a warmup and then sets it to a constant times the inverse square root of the step number, as in the original transformer."
axis: algorithm
aliases: [Inverse square root decay, Inverse square-root decay, Inverse square-root schedule, Inverse square root learning rate schedule]
source: "[[vaswani2017attention]]"
locator: "Section 5.3, Equation 3"
about: ["[[Learning rate schedules and warmup]]"]
warmup: yes
decay: inverse-square-root
review: draft
---

An **inverse square root schedule** is the learning-rate schedule that sets the learning rate at step $t$ of training to

$$\eta_t = \frac{1}{\sqrt{d_{\text{model}}}}\ \min\left(\frac{1}{\sqrt{t}},\ \frac{t}{T_{\mathrm{warmup}}^{3/2}}\right),$$

so that the rate rises linearly from zero over the first $T_{\mathrm{warmup}}$ steps and thereafter falls proportionally to the inverse square root of the step number. Apart from the step number, the formula has two quantities, the warmup length and the dimension $d_{\text{model}}$ of the model, and the two branches meet at $t = T_{\mathrm{warmup}}$, where the rate peaks at $1/\sqrt{d_{\text{model}} T_{\mathrm{warmup}}}$. It is the schedule of the original [[Transformers|transformer]], whose base model [[vaswani2017attention]] train with [[Adam]] at $T_{\mathrm{warmup}} = 4000$ and $d_{\text{model}} = 512$.

```quote
We varied the learning rate over the course of training, according to the formula:

$$lrate=d_{\text{model}}^{-0.5}\cdot\min({step\_num}^{-0.5},{step\_num}\cdot{warmup\_steps}^{-1.5})$$

(3)

This corresponds to increasing the learning rate linearly for the first $warmup\_steps$ training steps, and decreasing it thereafter proportionally to the inverse square root of the step number. We used $warmup\_steps=4000$.
```

> [!notation]
> - $T_{\mathrm{warmup}}$ — the number of initial steps over which the learning rate rises linearly, $4000$ in the source; the source writes it `warmup_steps`.
> - $d_{\text{model}}$ — the dimension of the token vectors; the source writes `d_model`.

## Remarks

- The source writes the learning rate as `lrate` and, in the same section, uses `\epsilon` for the constant of the Adam optimizer; the note writes the rate $\eta$, the wiki's symbol.
- After the warmup the rate is $1/\sqrt{d_{\text{model}} t}$: it falls without a floor, so each halving of the rate takes four times as many steps as the last, and the formula names no final step. The source ends the run by a number of steps instead, 100,000 for the base model (Section 5.2).
- $T_{\mathrm{warmup}} = 4000$ is the value the source states, and $d_{\text{model}} = 512$ the width it gives the base model (Section 3.1); since the peak rate is $1/\sqrt{d_{\text{model}} T_{\mathrm{warmup}}}$, the formula makes the rate lower at every step of a wider model. The source states the warmup length once, for the training regime of its models (Section 5), and gives no separate value for the big model, whose $d_{\text{model}}$ is 1024 and which it trains for 300,000 steps (Table 3, Section 5.2).
