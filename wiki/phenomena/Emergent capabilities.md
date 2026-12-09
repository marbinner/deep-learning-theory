---
type: phenomenon
summary: "Abilities that appear abruptly as scale grows, and the argument that some of this is an artefact of the metric."
home:
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
prerequisites: []
frameworks: []
models: []
status: contested
review: draft
---

> [!claim]
> Several language model tasks show performance near chance across orders of magnitude of model scale and then a sharp jump to well above chance; whether the jump is a real change in what the model can do, or a property of the metric and the measurement, is contested.

**Emergent capabilities** are abilities that [[wei2022emergent]] define as present in larger models but absent from smaller ones: a scaling curve that stays near-random until a critical scale, then rises to well above random ([[Emergent ability]]). [[wei2022emergent]] report such jumps on few-shot arithmetic, transliteration and question-answering tasks across the GPT-3, LaMDA, Gopher, Chinchilla and PaLM families (Section 3), and note that emergent abilities in NLP could go back to earlier work. [[schaeffer2023emergent]] argue that the same curves, re-examined with other metrics and better statistics, need not show jumps: the sharpness may be produced by nonlinear or discontinuous metrics rather than by changes in the models. The page records both sides.

## The phenomenon

![[Eight few-shot tasks jump from chance to above random with scale]]

![[Cross-entropy loss improves where the downstream metric stays at chance]]

The jumps are reported on the downstream metrics of the tasks themselves — exact match on arithmetic, BLEU on transliteration, accuracy on classification — and on BIG-Bench tasks such as TruthfulQA, MMLU and Word in Context. Alongside the jumps, [[wei2022emergent]] report that the cross-entropy loss on the same tasks improves at model scales where the downstream metric is close to random and does not improve, which shows that improvements in the log-likelihood of the target sequence can be masked by such downstream metrics ([[Cross-entropy loss improves where the downstream metric stays at chance]]). The authors read the two together: the tasks are still emergent, and the loss analysis does not say when the metric will rise.

## The smallest model that shows it

There is no single smallest model: the scale at which a task jumps is family-specific, and the same task can jump at different scales for different families. The arithmetic jump is at $2\cdot 10^{22}$ training FLOPs (13B parameters) for GPT-3 and at $10^{23}$ (68B parameters) for LaMDA; MMLU first rises above guessing at $3\text{–}5\cdot 10^{23}$ training FLOPs (70B–280B parameters) for GPT-3, Gopher and Chinchilla ([[wei2022emergent]], Section 3). Scale is not the only factor: PaLM 62B shows above-random performance on fourteen BIG-Bench tasks where GPT-3 175B and LaMDA 137B do not, despite fewer parameters and less training compute; the authors name high-quality training data, architectural differences and a different pre-training objective as candidate reasons, without ablating them (Section 5.2 and Appendix F). [[schaeffer2023emergent]] push the point further: with additional test data, every model in the InstructGPT/GPT-3 family has above-chance accuracy on the arithmetic tasks, so the models read as having no ability at small scale do have some.

## Explanations

> [!contested]
> [[wei2022emergent]] report the jumps as abilities that appear at scale, and find that the cross-entropy loss improves where the metric does not. [[schaeffer2023emergent]] explain the same curves without any change in the models: a smooth power-law fall in the per-token cross-entropy, viewed through a metric that needs every token of a long answer correct, becomes a sharp jump in the metric.

The metric account is made concrete in three tests of [[schaeffer2023emergent]]. Changing the metric while keeping the outputs fixed removes the jump on the arithmetic tasks: under token edit distance the same outputs improve smoothly with scale ([[Arithmetic emergence disappears under token edit distance and better statistics]]). Generating more test data raises the resolution of the measurement and shows above-chance accuracy for every model, which is what the resolution factor of the account predicts. And in a meta-analysis of BIG-Bench, claimed emergent abilities appear under at most 5 of the 39 preferred metrics, with Multiple Choice Grade and Exact String Match accounting for more than 92% of them, and LaMDA's abilities disappear under the continuous Brier Score ([[Claimed emergent abilities appear under at most five BIG-Bench metrics]]). The metric account also extends to vision: a threshold metric on the squared reconstruction error induces an apparent emergent reconstruction ability in shallow nonlinear autoencoders on CIFAR-100, and a subset-accuracy metric induces one in autoregressive transformers on Omniglot, where abrupt transitions had not been observed to the authors' knowledge.

The emergence side does not rest on the metric alone: [[wei2022emergent]] show that on three generative BIG-Bench tasks the emergent behaviour appears under every BIG-Bench metric, including metrics that award partial credit, and conclude that exact string match is not a complete explanation of emergence on generative tasks (Appendix A.2). [[schaeffer2023emergent]] themselves state that nothing in their paper claims that large language models cannot display emergent abilities.

## How robust is it?

The two sides are read differently: the jumps are reported as what the published curves show, and what they say about what the models cannot do is contested. The curve shape depends on the metric (the same outputs give a jump under accuracy and a smooth curve under token edit distance), on the resolution of the test set (more test data reveals above-chance accuracy for the smaller models), and on the model family (the same task jumps at different scales for different families, and PaLM 62B beats larger models on fourteen tasks). The loss-side observation is more robust: the cross-entropy improves at small scale on all six emergent tasks, and on the three generative tasks the error rate is nearly 100% under both greedy and sampled decoding while the loss falls. Whether any individual jump survives a change of metric varies by task: it disappears for LaMDA under the Brier Score, and it does not for the three generative tasks under any BIG-Bench metric.

## What is not understood

No account explains why a task's curve jumps at the scale it does. The metric account says the sharpness is in the metric and names what decides it — the metric's nonlinearity, the resolution of the test set and the sampling of the large models — but it does not say which tasks will be reported through sharp metrics; the loss analysis of [[wei2022emergent]] does not explain why the metric is emergent or predict the scale at which it rises. The distractor-task account of [[wei2023inverse]] — that medium models solve a spurious sub-task that hurts performance while large models ignore it — is a hypothesis offered for U-shaped scaling, not a mechanism established for emergence. The relation between the smooth loss and the task metric, the role of data quality and architecture in setting the scale of a jump, and whether the emergent behaviour on the generative tasks under all metrics is itself a metric artefact, are all open.