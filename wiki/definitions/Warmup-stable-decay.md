---
type: definition
kind: procedure
family: schedule
summary: The learning-rate schedule that raises the rate over a warmup, holds it constant through a stable phase of any length, and then decays it over a short remaining stage.
axis: algorithm
source: "[[hu2024minicpm]]"
locator: "Section 4.2, Equation 1; Section 6.2"
warmup: yes
decay: stable-then-decay
review: draft
---

**Warmup-stable-decay** is the three-stage learning-rate rule that, with a warmup of $T_{\mathrm{warmup}}$ steps and a peak rate $\eta_{\max}$, raises the rate linearly to $\eta_{\max}$ over the first $T_{\mathrm{warmup}}$ steps as in [[Linear warmup]], holds it at $\eta_{\max}$ through a stable stage of any length, and then, after the step $T_{\mathrm{stable}}$ at which that stage ends, multiplies it by a decreasing factor:

$$\eta_t = \begin{cases} \dfrac{t}{T_{\mathrm{warmup}}}\,\eta_{\max} & t \le T_{\mathrm{warmup}}, \\[2pt] \eta_{\max} & T_{\mathrm{warmup}} < t \le T_{\mathrm{stable}}, \\[2pt] f_{\mathrm{decay}}(t - T_{\mathrm{stable}})\,\eta_{\max} & t > T_{\mathrm{stable}}, \end{cases}$$

where $f_{\mathrm{decay}}$ is a decreasing function with $0 < f_{\mathrm{decay}} \le 1$. The total number of steps is not fixed by the rule: the stable stage can in principle be extended indefinitely, and a model is produced by branching a decaying run from a checkpoint of the stable stage. In the models that introduced it the factor is exponential: the source prints its form as `f(s-T)=0.5^{(s-S)/T}` with `T` set to 5000 steps, which at the 4M-token batch of Table 2 is 20B tokens, the length of the decay stage (Equation 1 uses `T` for the stable end step instead; the Remarks take this up).

```quote
In light of the above perspective, we propose to explicitly divide the training stage into the high learning rate stage and learning rate decay stage. We name it as the Warmup-Stable-Decay (WSD) LRS. Especially, the WSD LRS contains three stages: the warmup stage (whose end step is denoted by $W$), the stable training stage (whose end step is denoted by $T$), and the remaining decay stage. The function form of WSD is:

$$WSD(T;s)=\begin{cases}&\frac{s}{W}\eta,\quad s<W\\ &\eta,\quad W<s<T\\ &f(s-T)\eta,\quad T<s<S\\ \end{cases}$$

(1)

where $0<f(s-T)\leq 1$ is a decreasing function about $s$, $\eta$ is the maximum learning rate.

[...]

For the specific annealing form of the WSD scheduler, we employ exponential annealing, i.e. $f(s-T)=0.5^{(s-S)/T}$, in which $T$ is set to be 5000 steps (20B tokens).
```

> [!notation]
> - $T_{\mathrm{stable}}$ — the step at which the stable stage ends and the decay begins; the source writes it `T`.
> - $f_{\mathrm{decay}}$ — the decreasing factor of the decay stage, $0 < f_{\mathrm{decay}} \le 1$; the source writes it `f`.

## Remarks

- The source's `s` counts the steps of the whole run and its `WSD(T;s)` is the rate at step `s`; the formula above translates its `s` to the wiki's $t$, its `W` to $T_{\mathrm{warmup}}$, its `T` to $T_{\mathrm{stable}}$ and its `η` to $\eta_{\max}$. Its `S` is the stop point of the run, which the schedule itself leaves open.
- In the released [[MiniCPM-2B|MiniCPM]] models the decay is exponential: the source writes `f(s-T)=0.5^{(s-S)/T}` with `T` set to 5000 steps (20B tokens). Equation 1 makes `T` the stable end step, but 5000 steps at the 4M-token batch of Table 2 is 20B tokens, the length of the decay stage, while Section 6.2 gives the stable stage as about 1T tokens; with the 5000 steps read as the decay length, the factor falls from $0.5^{-1}=2$ at the start of the decay to $1$ at the stop — decreasing, as the source requires, but greater than 1 throughout the decay stage except at its end, so outside the source's bound `0 < f ≤ 1`. What form the authors intended the printed one to be is not stated. The decay stage of those runs mixes the pre-training data with diverse high-quality and instruction data, which the source finds gives larger benchmark gains than leaving that data to a later supervised fine-tuning stage.
- The source measures that a decay of about 10% of the total tokens is enough to reach the best results, while a decay of 2.5% falls short, and reports that the training loss drops sharply during the decay stage, to a loss equal to or lower than a cosine schedule of the same total length.
- Because the stable stage does not fix the total number of steps, a checkpoint of it can be resumed with the same constant rate and trained on more data, and the decay can be run again from it to produce a model at any compute budget; the source uses this to measure the data-model scaling law at linear rather than quadratic cost.
- The source states the schedule for language-model pre-training with the Adam optimizer; it proves nothing about the schedule.
