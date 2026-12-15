---
type: open-problem
summary: "Which algorithmic tasks retain a provable advantage from intermediate tokens when each token has a small probability of error?"
home: "[[Open problems]]"
prerequisites: ["[[Chain-of-thought expressivity]]", "[[Error accumulation in autoregressive generation]]"]
status: open
review: draft
---

> [!open]
> For which algorithmic tasks does a decoder-only transformer with [[Chain of thought|intermediate decoding steps]] still solve the task when each emitted token is wrong independently with a small probability $\varepsilon$, and which tasks does the noise destroy even though the noiseless chain solves it?

## The question

The question is the hub's: "Which algorithmic tasks retain a provable advantage from intermediate tokens when each token has a small probability of error?" ([[Open problems]], "Expressivity and computation".) No paper states it as a conjecture, so there is no conjecture note above to embed; what is missing for a precise statement is a model of the noise and a definition of the advantage to be proved or refuted. Two ingredients of an answer already exist in the wiki. The expressivity theory gives, for each task, the number of [[Intermediate decoding steps|decoding steps]] that solves it noiselessly: a linear number of steps recognises every regular language ([[Linear chain of thought recognizes every regular language]]) and a polynomial number gives exactly $\mathsf{P}/\mathsf{poly}$ ([[Chain of thought simulates circuits of its size]]). The error-accumulation theory gives the cost of noise on a chain whose tokens are read by the steps that follow: with a per-token error $\varepsilon$ on the correct prefix, the probability that a response of length $T$ is exactly correct is about $\exp\bigl( T \log(1-\varepsilon) \bigr)$ ([[The probability of an exactly correct generation falls exponentially with its length]]). What no source supplies is the behaviour in between: for a task such as the word problem of the permutation group $S_5$, or arithmetic expression evaluation, which are solved noiselessly by a constant-depth transformer with $n$ steps, does an error rate $\varepsilon$ per token leave the answer correct with probability tending to one as $n$ grows, or does it drive the success probability to zero? A task retains the advantage of intermediate tokens when, at some $\varepsilon>0$, the noisy chain still solves it with probability tending to one and the noiseless bound is the only reason the task was hard — a definition this page proposes, since no source states one; the open question is which tasks those are, and what the threshold on $\varepsilon$ is as a function of the number of steps.

## What is known

The noiseless side is proved. A constant-depth constant-precision decoder-only transformer with $O(\log n)$ embedding and $T(n)$ steps solves every problem of circuits of size $O(T(n))$, and with polynomial steps the class is exactly $\mathsf{P}/\mathsf{poly}$:

![[Chain of thought simulates circuits of its size]]

Every regular language, including the word problem of $S_5$, is recognized with a linear number of steps:

![[Linear chain of thought recognizes every regular language]]

A trained transformer can also be robust to noise in its training data: a three-layer transformer trained on arithmetic with 30 per cent of the intermediate steps omitted and a further 30 per cent of the remaining steps single-token corrupted (the paper's $\gamma=0.3$) still achieves more than 95 per cent accuracy (95.8 per cent, Appendix I, Table 1):

> [!notation]
> - $\gamma$ — the source's corruption-and-omission rate on the training data: at rate $\gamma$, that fraction of the intermediate steps is omitted and that fraction of the remaining steps is single-token corrupted ([[feng2023revealing]], Appendix I).

![[Chain of thought beats direct prediction on serial tasks in experiments]]

The noisy side is measured, not proved, and the measurements pull in two directions. On the one hand, step errors in mathematical chains of thought are not independent draws: an error at one step raises the error probability of the next by a factor of $1.4$ to $3.0$, so the failure rate of a chain is worse than the independent model $1-(1-\varepsilon)^n$ predicts:

![[The self-excitation ratio of step errors in a chain of thought]]

On the other hand, a single injected error does not decide the answer: it lifts downstream error rates by $1.4$ to $2.5$ times, yet $75$ to $95$ per cent of injected chains still produce the correct final answer, and reasoning models recover from benign, neutral and adversarial interventions on their own chain of thought, with robustness growing with model size and falling for interventions at early timesteps:

![[One injected token error leaves most chains correct]]

![[Reasoning models recover from interventions on their chain of thought]]

Neither measurement is about the algorithmic tasks of the expressivity theory, and neither is a bound: the sources report that trained models on mathematical and logical benchmarks tolerate corrupted steps, and say nothing about which tasks a noisy chain can still solve. On the reading of this page, the gap between the two sides is the question.

## What a solution would have to show

This page asks of a solution the following; the section is the page's own prescription, and the requirements it lists are the page's, not any source's.

A solution would have to give, for a stated noise model — each emitted token wrong independently with probability $\varepsilon$, or wrong with a probability that grows with the number of preceding errors, the second being what [[The self-excitation ratio of step errors in a chain of thought]] measures — and for a task of the expressivity hierarchy, one of the two:

- a construction and a proof that a constant-depth transformer with $t(n)$ intermediate steps solves the task with probability tending to one as $n$ grows for every $\varepsilon$ below an explicit threshold, the threshold falling to zero as $t(n)$ grows; or
- a lower bound showing that for $\varepsilon$ above some threshold no transformer of the class solves the task with probability tending to one, the noiseless result of [[Chain of thought simulates circuits of its size]] then being the only reason the task was hard.

The existing results leave out of this every part of the setup that the measurements do not report: the initialization, the objective and, for the injected-error results, the regime. A solution would also have to say what happens when the errors are self-exciting rather than independent, since the measured ratio is above one, and whether the recovery the measurements observe — doubt expressions, re-derivation, the answer surviving the corruption of its premises — can be modelled at all inside the idealized class.

## Approaches tried

Three approaches bear on the question, none of them aimed at it.

- **Corrupting the training data.** [[feng2023revealing]] train on arithmetic with 30 per cent of the intermediate steps omitted and a further 30 per cent of the remaining steps single-token corrupted and find the three-layer chain-of-thought model still above 95 per cent accuracy ([[Chain of thought beats direct prediction on serial tasks in experiments]]). This measures robustness of learning to noisy demonstrations, not the reliability of a chain that is generated and read at inference; it says nothing about which tasks a noisy chain solves.
- **Injecting errors into a generated chain.** [[firke2026cascade]] inject a single arithmetic-operand error into correctly-solved chains across six architectures and find the downstream error rate lifted $1.4$ to $2.5$ times with $75$ to $95$ per cent of chains still correct, and [[vonrecum2026robust]] perturb the own chain of thought of nine reasoning models with seven interventions and find near-perfect majority robustness in most cases, growing with model size and falling for early interventions. Both measure trained models on benchmarks; neither gives a bound, and neither touches the algorithmic tasks of the expressivity theory. The interventions are local to the chain at a point — [[firke2026cascade]] corrupts one arithmetic operand at a fixed position, and six of the seven interventions of [[vonrecum2026robust]] alter only the last step before the model resumes (the paraphrasing intervention rewrites the whole chain) — while the question is about a chain whose every token carries the error probability; this comparison is this page's own.
- **The expressivity theory itself.** [[li2024chain]] and [[merrill2024expressive]] construct the noiseless chains and place the classes; their constructions write exact values as tokens, and no source states what happens to them when a fraction of the tokens is wrong. The question asks for the first analysis that carries the noise model of [[Compounding of errors]] into the class $\mathsf{CoT}$.