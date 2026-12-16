---
type: concept
summary: "What a frozen model can be made to compute by the choice of its prompt or of a trained prefix."
home: "[[Expressivity]]"
prerequisites: ["[[Expressivity of transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A frozen transformer has, within one architecture, two distinct routes to more computed power: a prompt written into its context can encode any computable function for a constructed transformer to execute step by step, and a trained prefix can match full fine-tuning on language understanding tasks — but neither route comes with a guarantee that training or a hand-written prompt will find the right one.

**Expressivity of prompting** is the study of what a model's computation is extended by, and not changed: the prompt — the tokens prepended to the input, discrete or continuous — is where the extension lives, and the model's weights stay fixed underneath it. The phrase covers two things the literature keeps apart. One is the expressiveness of a *hand- or search-chosen* prompt for a frozen model, and the question there is what class of computations prompts can encode: [[qiu2025ask]] show that one finite-size decoder-only transformer computes every computable function under prompting, the function written into the prompt as a program the transformer executes ([[A single finite-size transformer computes every computable function under prompting]]), and [[schuurmans2024autoregressive]] show a released model, gemini-1.5-pro-001, simulating a universal Lag system under one system prompt and extended autoregressive decoding ([[A released language model simulates a universal Lag system under extended autoregressive decoding]]). The other is the expressiveness of a *trained* prefix — a [[soft prompt]] — under [[Model weights frozen during adaptation]], and the question there is empirical: how much of fine-tuning's task performance a trained prefix can carry. [[lester2021power]] find that input-layer soft prompts match full model tuning only once the frozen model reaches 11 billion parameters ([[Prompt tuning of a frozen model matches full fine-tuning at large scale]]); [[liu2022ptuning]] find that prompts prepended at every layer match fine-tuning from 335M parameters upward, on the same benchmarks ([[Deep prompts match fine-tuning at every model scale on NLU tasks]]). The page states both kinds of result, and what neither says.

## Intuition

A prompt is the only part of a frozen model's input that the user controls, and it enters the computation as data: the weights route it through the same layers as the rest of the input, but nothing about the prompt changes those layers. Expressivity of prompting asks how much this one channel can carry.

The two results answer for two different meanings of "carry". For the constructed transformer of [[qiu2025ask]], the prompt carries a program: the function to compute is written into the prompt as the instruction sequence of a two-tape Post-Turing machine, and the transformer's chain-of-thought steps execute it, recording every step as tokens. The computation is unbounded because the execution is unbounded — each decoding step is one layer-deep computation, and the tokens written so far are the machine's tape. The prompt need not carry the answer, only the rules: the input can be arbitrarily long, and the same transformer answers every function it is prompted with.

For the trained prefix of [[lester2021power]] and [[liu2022ptuning]], the prompt carries a task, learned rather than written: gradient descent on the task's labeled examples fits a small matrix of vectors to steer the frozen model's behavior. The capacity question here is how much steering such a matrix can do. [[lester2021power]] report that prompt tuning becomes more competitive with scale: at 11 billion parameters the tuned prompt matches model tuning on SuperGLUE (Section 3.1), and in the prompt-length ablation the larger the model, the less conditioning signal is needed — the XXL model performs well even with a single-token prompt (Section 3.2). [[li2021prefix]] measure the embedding-layer setting themselves: tuning only the embedding layer underperforms the full prefix on E2E (62.2 BLEU at its best against 69.7), which they read as the embedding-layer setting not being sufficiently expressive (Section 7.2). [[liu2022ptuning]] implement deep prompt tuning — prompts prepended at every layer — and report that it matches fine-tuning at every scale they test, on SuperGLUE and on sequence labeling tasks where input-layer prompts fall short (Sections 3.2 and 4).

## The smallest model that shows it

The theorems are about constructions, not measurements, so the smallest setting is the construction itself. [[qiu2025ask]] build one object for every function: a decoder-only transformer with hardmax attention, ReLU feed-forward layers and causal attention, over a 23-token alphabet, with a tokenizer and a readout map of linear time; the prompt is the instruction sequence of the function's two-tape Post-Turing machine, and the transformer's chain-of-thought steps are the machine's steps. What is new in this construction over the prior Turing-completeness results is the paradigm it fits: one fixed finite-size transformer for every function, with a prompt per function, where the earlier constructions of Pérez et al. give a transformer per task ([[qiu2025ask]], Section 1). The construction assumes hardmax attention, as a realistic abstraction of softmax (Section 2), and exact arithmetic (footnote of Theorem 3.1); its Remarks rule out three trivial readings of the theorem — memorization, self-answering and tautology ([[A single finite-size transformer computes every computable function under prompting]]).

The empirical results have no smallest model in the same sense; their setting is the smallest one measured. [[lester2021power]] measure five T5 sizes from Small to XXL; the gap with full tuning is widest at Small and closes monotonically, meeting at XXL (11 billion parameters) with over 20,000 times fewer task-specific parameters ([[lester2021power]], Section 3.1, Figure 1). [[liu2022ptuning]] measure from BERT-large (335M) upward: at that smallest scale, deep prompt tuning already matches fine-tuning on SuperGLUE (77.7 versus 77.7 on BoolQ, 94.6 versus 94.6 on CB, Table 2), where input-layer prompt tuning scores 67.2 and 80.4.

## Formal statement

The setting is a frozen transformer — weights fixed — reading a prompt and an input, and generating an answer autoregressively. The two routes differ in what the prompt is: a discrete token string chosen by whoever writes it ([[Intermediate decoding steps]] for the transformer that executes it), or a matrix of continuous vectors trained on labeled examples ([[Soft prompt]]).

The expressiveness theorem, with its complexity bounds:

![[A single finite-size transformer computes every computable function under prompting]]

The construction result for a released model:

![[A released language model simulates a universal Lag system under extended autoregressive decoding]]

The trained-prefix measurements, one at the input layer and one at every layer:

![[Prompt tuning of a frozen model matches full fine-tuning at large scale]]

![[Deep prompts match fine-tuning at every model scale on NLU tasks]]

The page reads the two theorems together, though neither paper compares itself with the other: in both, the prompt is a program the frozen weights execute — in [[qiu2025ask]] the function is encoded as a two-tape Post-Turing machine in the prompt and executed step by step through chain-of-thought steps (Section 3), in [[schuurmans2024autoregressive]] a system prompt drives the model through the 2027 production rules of a universal Lag system under extended decoding (Section 8). The measurements concern a different kind of object: the trained prefix carries a task, and what the benchmarks measure is how well the frozen model answers with it.

## Evidence and limits

The theorems are proved about idealized or specific objects, and each names its own limits. [[qiu2025ask]] construct their transformer with hardmax attention and assume every arithmetic operation exact (footnote of Theorem 3.1); the paper's own concluding remarks call the gap between hardmax and the softmax of real-world transformers a limitation of the area (Appendix D). The result is about one constructed transformer and the prompts for it: it proves expressiveness, and says nothing about whether training finds such behavior. [[schuurmans2024autoregressive]] verify their claim by enumeration — each of the 2027 production rules of the universal Lag system is applied by gemini-1.5-pro-001 under greedy decoding with fixed seeds — and the step from "applies every rule" to "computes any computable function" goes through the Church-Turing thesis, which the paper states as its basis; the extended decoding, under which emitted tokens extend the sequence and the window advances, is a generalization of standard serving, and the paper expects the result for almost all released models without having verified it on others (Section 10).

The trained-prefix results are measurements on a handful of frozen model families over a range of about a thousandfold in parameters, and they carry the limits of benchmark experiments. [[lester2021power]] tune public T5.1.1 checkpoints on eight SuperGLUE tasks, with three runs per configuration; the trend "prompt tuning becomes more competitive with scale" is stated from five sizes of one model family. [[liu2022ptuning]] measure frozen BERT-family encoders on SuperGLUE and on sequence labeling benchmarks, and report no number of runs per configuration; their claim of universality is over the scales and tasks they test. Neither paper proves anything, and neither measures what a prompt can express: the benchmarks ask how well a frozen model answers, not what it can compute. The theorems and the measurements also stay apart: [[qiu2025ask]] themselves note that the existence of a prompting-complete transformer "does not necessarily imply that a Transformer effectively learns to simulate any 2-PTMs through CoT steps" (Appendix D), and the benchmark papers say nothing about programs or computable functions.

## Relation to other ideas

- [[Expressivity of transformers]] is the parent question: what a transformer computes with its weights fixed. Prompting moves the variable part of the computation from the weights into the input.
- [[Turing completeness of transformers]] and [[Chain-of-thought expressivity]] are the siblings this page leans on: the prompt-execution theorems of [[qiu2025ask]] and [[schuurmans2024autoregressive]] are chain-of-thought results — the prompt is executed through the decoding steps — and the intermediate-step results of that page say how much computation a fixed number of decoding steps can reach, which these theorems exceed only by growing the steps with the computation.
- [[In-context learning]] and [[In-context learning as Bayesian inference]]: in-context learning reads task information from demonstrations in the prompt with nothing trained, while prompt tuning trains the prefix instead; [[liu2021gpt]] measure the instability of manual discrete prompts, which P-Tuning was proposed to stabilize (Sections 1 and 3). The page reads the two as the discrete and the trained end of one channel; no source of this change makes that connection.
- [[RASP]]: the programming view of the prompt — the prompt as a program the model executes — is the view [[qiu2025ask]] make literal with their instruction sequences.
- [[Emergent capabilities]]: [[lester2021power]] report that prompt tuning becomes more competitive with model tuning as the frozen model grows, matching it at 11 billion parameters (Section 3.1) — the page reads this as one measured case of capability appearing with scale; neither it nor [[liu2022ptuning]] connects the finding to emergence. [[liu2022ptuning]] attribute the input-layer shortfall to the limited number of tunable parameters and the indirect impact of the input embeddings on the prediction, and show that prompts at every layer close the gap at every scale they test (Sections 3.2 and 4.1).