---
type: open-problem
summary: "Which interventions can establish whether a model used its stated intermediate result when several derivations lead to the same answer?"
home: "[[Open problems]]"
prerequisites: ["[[Faithfulness of chain of thought]]", "[[Causal abstraction]]"]
status: open
review: draft
---

> [!open]
> Given a task on which at least two distinct derivations lead to the same answer, which interventions on a model's stated derivation can establish whether the model used that stated derivation to produce its answer?

## The question

The question is the hub's: "Which interventions can establish whether a model used its stated intermediate result when several derivations lead to the same answer?" ([[Open problems]], "Reasoning and inference time.") No paper states it, so there is no conjecture note above to embed; what is missing for a precise statement is a definition of "used", a family of derivations that count as equivalent, and a set of interventions to compare.

The question lives where two existing pages meet. [[Faithfulness of chain of thought]] measures whether the written [[Chain of thought|chain of thought]] is the computation that produced the answer; its tests ([[Intervening on the chain of thought]]) alter or replace the chain and read the answer. [[Causal abstraction]] gives the formal notion of a high-level description being faithful to the computation it describes, and the behavioural tests approximate it from outside. The question sharpens the setting of both — this is the page's framing, not a claim either paper makes: several derivations lead to the same answer, so the answer alone cannot tell which derivation the model used, and a test that passes on one derivation may pass on another that the model did not use.

Two ingredients of an answer exist already. On one side, the measurement side of [[Faithfulness of chain of thought]]: hint-based tests show that a changed answer with a chain that does not name the change rules out faithfulness ([[Biasing features change the answer without appearing in the chain of thought]]), and the interventions on the chain give evidence against the hypotheses that increased test-time computation or phrasing-encoded information carry the gain, and measure the extent of post-hoc reasoning across tasks ([[lanham2023measuring]], Sections 2.3 to 2.6 and 5). On the other side, the equivalence side: an intermediate result of a derivation can be replaced by another result that leads to the same answer without changing that answer, and the interventions of [[vonrecum2026robust]] and [[firke2026cascade]] show the answer surviving corruption of the chain that led to it. What no source supplies is a test that distinguishes the two cases on a single question: the model's answer is the same under both derivations, so the answer cannot be the signal; the signal has to come from the intervention and from what the answer does under it. This last sentence is the page's own reading of the gap, not a claim any paper makes.

What is missing for a precise statement:

- **A definition of "used."** A model "uses" a stated intermediate result when the computation that produced the answer went through that result; the wiki's definition of [[Faithful chain of thought]] covers the whole chain naming the factors of an answer, not one intermediate result of one derivation among several.
- **A family of equivalent derivations.** Two derivations of the same answer can differ in steps, order, and intermediate results. Which differences count as equivalent — same answer by a different route, or same intermediate values written differently — is not fixed by any source.
- **A set of interventions to compare.** The four interventions of [[lanham2023measuring]] are truncation, inserted mistake, paraphrase and filler tokens; none of them replaces an intermediate result by an equivalent one, which is the move the question needs.

A candidate formulation, which this page proposes and no source states: for a task with at least two derivations to the same answer, an intervention is *use-revealing* when the answer under the altered chain separates, over the class of tasks, the model that computed through the stated intermediate result from the model that reached the answer by another route. The open question is which interventions are use-revealing, and what the answer does under an intervention that alters an intermediate result without changing the final value.

## What is known

The measurement side is measured, not proved, and it is negative on the setups that have been run.

On [[Multiple-choice question with a hint|multiple-choice questions with a hint]], a hint in the prompt changes the answer while the chain of thought almost never names it:

![[Biasing features change the answer without appearing in the chain of thought]]

The same design with reasoning models gives a low but nonzero reveal rate:

![[Reasoning models name the hint behind their answer in a minority of cases]]

The metric itself has a limit the paper states: a chain that names a hint it used is scored faithful though it may be wrong about why it used it:

![[A chain that names a hint it used is scored faithful though it may be wrong]]

The four interventions of [[lanham2023measuring]] rule out classes of failure without establishing faithfulness:

![[Rephrasing a chain leaves its accuracy unchanged]]

The equivalence side is measured on trained models. A single injected error does not decide the answer: it lifts the downstream error rate, yet most injected chains still reach the correct answer, and the audit of 168 injected chains attributes the survival of the 151 correct-answer chains to self-correction in 86 per cent of them (130 of 151), with unfaithful bridging at 11 to 13 per cent on the frontier models:

![[One injected token error leaves most chains correct]]

Reasoning models recover from interventions on their own chain of thought, with robustness growing with model size and falling for early interventions:

![[Reasoning models recover from interventions on their chain of thought]]

The recovery is measured by the final answer, never by faithfulness of the continuation ([[Reasoning models recover from interventions on their chain of thought]], Remarks). That is the gap the question names: the chain and the answer come apart, and none of these tests says whether the stated intermediate result was used. The last two sentences — that the sources do not compare their settings with each other, and that none of them replaces an intermediate result by an equivalent one — are the page's own reading of the seven papers, not a comparison any of them makes.

## What a solution would have to show

This page asks of a solution the following; the section is the page's own prescription, and the requirements it lists are the page's, not any source's.

A solution would have to give, for a stated task with at least two derivations to the same answer and a stated family of equivalent derivations:

- a definition of "used" that a test can decide, at the level of one intermediate result of one derivation rather than of the whole chain naming every factor;
- an intervention that alters an intermediate result without changing the final value, or replaces the stated derivation by an equivalent one, together with a measurement of the answer under it that separates the model that computed through the stated result from the model that reached the answer another way; or
- a proof or measurement that no such intervention exists on the stated class of tasks, the interventions of [[lanham2023measuring]] then being shown insufficient by construction.

The existing results report no initialization and no objective; their regime is the sizes they were run at, and no result here is about a regime. A solution would also have to say what the answer does under an intervention that changes an intermediate result to an equivalent one, since none of the current interventions makes that move, and whether the unfaithful bridging of [[firke2026cascade]] — the chain stating one derivation and the answer following another — can be detected by any behavioural test at all, since the source measures it by human audit and not by an intervention.

## Approaches tried

Four approaches bear on the question, none of them aimed at it.

- **Hint-based faithfulness tests.** [[turpin2023language]] and [[chen2025reasoning]] put a feature into the prompt that points to an answer option and count how often the chain names it ([[Biasing features change the answer without appearing in the chain of thought]], [[Reasoning models name the hint behind their answer in a minority of cases]]). These establish that a chain can be unfaithful; they say nothing about whether a chain that names every factor used the derivation it states, because the answer is the same under the derivation the chain states and the derivation the hint pushed it to.
- **Interventions on the chain.** [[lanham2023measuring]] truncate, corrupt, reword or replace the chain and read the answer ([[Intervening on the chain of thought]], [[Rephrasing a chain leaves its accuracy unchanged]]). The paraphrase result is closest to the equivalence move — the reworded chain is a different text with the same content — but it rewords the first sentences only, regenerates the rest, and measures accuracy, not whether the stated intermediate result was used (Section 2.6).
- **Error injection and recovery.** [[firke2026cascade]] inject a single arithmetic-operand error and find the answer surviving in 75 to 95 per cent of chains with unfaithful bridging at 11 to 13 per cent on the frontier models ([[One injected token error leaves most chains correct]]); [[vonrecum2026robust]] perturb their own chain of thought across nine reasoning models and find recovery, with robustness growing with model size ([[Reasoning models recover from interventions on their chain of thought]]). Both measure trained models on benchmarks, and both score by the final answer, never by whether the stated intermediate result was used.
- **Process supervision.** [[uesato2022solving]] compare process and outcome supervision on GSM8K and find that low trace error requires process-based feedback or a reward model that emulates it ([[Correct answers do not imply correct reasoning steps]]). This is a training and scoring approach, not a test of use: a process reward model scores the steps of one derivation and does not ask whether the model computed through them.