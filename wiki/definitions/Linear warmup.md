---
type: definition
kind: procedure
family: schedule
axis: algorithm
aliases: [Warmup, Learning rate warm-up, Learning rate ramp-up]
summary: The rule that raises the learning rate from zero to its maximum over a set number of steps at the start of training, before the decay schedule takes over.
source: "[[xiong2020layer]]"
locator: "Section 3.2, Equation 1"
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**Linear warmup** is the rule that, for a given number of initial steps $T_{\mathrm{warmup}}$ and a maximum learning rate $\eta_{\max}$, sets the learning rate at step $t \le T_{\mathrm{warmup}}$ to

$$\eta_t = \frac{t}{T_{\mathrm{warmup}}} \, \eta_{\max},$$

so that it grows linearly from zero to $\eta_{\max}$ and, after step $T_{\mathrm{warmup}}$, is set by the decay schedule that follows it. The rule was used for the [[Transformers]] of [[vaswani2017attention]] inside the minimum of their Equation 3, with the source's `warmup_steps` set to 4000, and [[xiong2020layer]] state it in this form for the Post-LN transformer, where it is essential: without it the model trained with [[Adam]] reaches only 8.45 BLEU on IWSLT 2014 German-English, against around 34 with it.

```quote
We denote the learning rate of the $t$-th iteration as $\text{lr}(t)$ and the maximum learning rate during training as $\text{lr}_{max}$. Given a predefined time frame $T_{\text{warmup}}$, the learning rate scheduler for the first $T_{\text{warmup}}$ iterations (Vaswani et al., 2018) is defined as

$\displaystyle\text{lr}(t)=\frac{t}{T_{\text{warmup}}}\text{lr}_{max},t\leq T_{\text{warmup}}.$

After this warm-up stage, the learning rate will be set by classical learning rate schedulers, such as the linear decay, the inverse square-root decay, or forced decay at particular iterations.
```

> [!notation]
> - $T_{\mathrm{warmup}}$ — the number of initial steps over which the learning rate is raised from zero; the source writes it `T_warmup`.

## Remarks

- The sources differ in what the rate is at step zero. [[xiong2020layer]] write the rule as above, from zero; [[goyal2017accurate]] start from the small-batch learning rate $\eta$ rather than from zero and ramp linearly to the large-batch rate $\hat{\eta} = k\eta$ over 5 epochs; [[vaswani2017attention]] write the rule inside a minimum with the inverse square root decay, which starts the rate at zero and peaks at step `warmup_steps`.
- The duration is a hyper-parameter that matters: [[xiong2020layer]] report that setting it to 500 instead of 4000 costs the model 31.16 and 2.77 BLEU at two maximum learning rates, against around 34 at 4000.
- Warmup is not specific to adaptive optimizers: [[xiong2020layer]] find that it helps vanilla [[Stochastic gradient descent (definition)|SGD]] too, and [[liu2020understanding]] report that it has been found useful for plain SGD.
- The ramp avoids a sudden increase of the learning rate; [[goyal2017accurate]] find that a constant low learning rate followed by a jump back to the target rate makes the training error spike and never fully recover, at a large batch size.
