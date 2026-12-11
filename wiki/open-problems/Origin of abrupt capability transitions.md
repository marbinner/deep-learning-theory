---
type: open-problem
summary: "When and why a capability appears suddenly rather than gradually, and whether the abruptness is in the model or in the measurement."
home: "[[Open problems]]"
prerequisites: ["[[Emergent capabilities]]", "[[Abrupt transitions in training]]", "[[Grokking]]"]
status: open
review: draft
---

> [!open]
> Some abilities are reported to appear suddenly as a model is made larger or trained longer. It is not settled whether the jump is a change in what the model can do or a property of the measurement, nor what sets the scale or the training step at which it happens.

The page is about changes in what a model does that are confined to a narrow range of model scale or of training time: performance stays at one level over orders of magnitude and then rises, or a loss that has been flat falls to its optimum in a few steps. The page collects the question of their origin. Two bodies of evidence bear on it and are reported in different settings: the scaling curves of large language models, where the axis is training compute or the number of parameters ([[wei2022emergent]]), and the training curves of small transformers on algorithmic tasks and of language models during pre-training, where the axis is the training step ([[gopalani2025plateau]], [[olsson2022induction]]). No cited source derives one from the other: [[gopalani2025plateau]] describe abrupt learning as "often considered an example of the broader phenomenon of 'emergence'" and state that a unifying account is missing, and [[wei2022emergent]] state that there are few compelling explanations for why the abilities they survey emerge as they do.

## The question

The question has two parts that a solution has to keep apart.

The first is whether a reported jump is in the model at all. A model family may improve smoothly at a task while the metric that scores it stays at chance and then jumps, because the metric needs a whole answer to be correct; or the metric may be discontinuous in the per-token error. The alternative is a change in what the model computes: a circuit that was absent forms, or the solution that training selects changes. The two are distinguished by holding the model outputs fixed and changing the metric, and by measuring an intermediate quantity at the scale or the step at which the jump is reported.

The second is what sets the location and the abruptness of a transition that is in the model. For a jump with scale, this is a function from the data distribution, the architecture and the training procedure to the scale at which the ability appears; for a jump during training, it is a function from the task, the architecture and the optimizer to the step at which the plateau ends. [[wei2022emergent]] define the scale version in [[Emergent ability]] and call the qualitative change a phase transition. No cited source states the general question as a single conjecture, so this page states none of its own; what it can do is say what each result establishes and what a solution would have to add.

![[Emergent ability]]

## What is known

### The jump with scale

The observation that gives the question its name is a set of scaling curves. [[wei2022emergent]] report eight few-shot tasks, across five language model families, on which performance is at chance over several orders of magnitude of training compute and then rises to well above chance at a particular scale. The arithmetic task is one example: GPT-3 is close to zero until $2\cdot 10^{22}$ training FLOPs and LaMDA until $10^{23}$, and the same shape appears on transliteration, unscrambling, question answering and MMLU.

![[Eight few-shot tasks jump from chance to above random with scale]]

The scale is not a property of the task alone. [[wei2022emergent]] report fourteen BIG-Bench tasks on which LaMDA 137B and GPT-3 175B are near random while PaLM 62B, with fewer parameters and less training compute, is above random, and name higher-quality training data and architectural differences as candidate reasons without ablating them (Section 5.2). They also state that the scale at which an ability is first observed depends on factors such as the quality of the data and is not an immutable property of the ability (Section 2). What the curves do not give is a mechanism: the paper says that there are few compelling explanations for why the abilities emerge as they do and that its own analyses do not explain why the downstream metrics are emergent or predict the scale at which emergence occurs (Sections 5.1 and 5.6).

### The metric account

A systematic account of the first part of the question is that the jump can be in the measurement. [[schaeffer2023emergent]] observe that a model family's per-token cross-entropy can fall smoothly with scale while a metric that requires every token of an answer to be correct stays near zero and then rises. They give a derivation of the shape: if the per-token loss falls as a power law and the tokens are scored independently, a metric that requires all tokens correct reports the per-token probability raised to the power of the target length, so the same loss fall is compressed into a narrower range the longer the target is, while a metric linear in the per-token error, such as token edit distance, follows the loss smoothly.

![[A metric that requires every token correct turns a smooth loss into a sharp jump]]

[[schaeffer2023emergent]] test the derivation on outputs rather than on models. Changing the metric from accuracy to token edit distance, with the InstructGPT/GPT-3 outputs held fixed, replaces the jump on two arithmetic tasks by a smooth curve; generating more test data raises the resolution and shows above-chance accuracy for every model in the family, including the smallest. In a meta-analysis of BIG-Bench, the claimed emergent abilities appear under at most 5 of the 39 preferred metrics, and two metrics account for more than 92% of them; on LaMDA the abilities measured under Multiple Choice Grade disappear under the continuous Brier Score.

![[Arithmetic emergence disappears under token edit distance and better statistics]]

![[Claimed emergent abilities appear under at most five BIG-Bench metrics]]

[[wei2022emergent]] also report the loss side of the picture. On six emergent few-shot BIG-Bench tasks, the cross-entropy loss of the pre-trained models falls at scales where the downstream metric is close to random, so the metric hides an improvement that the loss already shows; the authors state that this analysis does not explain why the metric is emergent or predict the scale at which it rises. The same paper states that metrics that give no partial credit are at best an incomplete explanation, because emergent abilities are still observed on many classification tasks (Section 5.1).

![[Cross-entropy loss improves where the downstream metric stays at chance]]

The metric account does not claim that every jump is a mirage. [[schaeffer2023emergent]] state in their discussion that nothing in the paper should be interpreted as claiming that large language models cannot display emergent abilities, and that previously claimed abilities might be a mirage induced by the researcher's analyses (Section 7). The question of which jumps are not a metric effect is left open: the metric account does not identify such a task, and the loss analysis does not predict where a downstream metric will rise.

### The jump during training

A second body of evidence puts the jump on the axis of training time rather than scale. [[gopalani2025plateau]] report that a transformer trained on an algorithmic task with fresh data at every step can keep its loss at a sub-optimal value for a long plateau and then drop to the optimal value in a few steps, with accuracy rising at the same time. During the plateau the model often already predicts the easier part of the task; its outputs typically repeat, its hidden states collapse towards one another, and a measure of the attention map's progress towards the optimal pattern rises gradually before the loss drops. Biasing the attention scores towards the optimal pattern shortens the plateau and reduces the repetitions and the collapse; biasing them away does the opposite.

![[Transformers on algorithmic tasks show abrupt learning after a loss plateau]]

[[gopalani2025plateau]] present this as evidence that the attention map is a bottleneck, not as a derivation of the drop time: the paper states that a rigorous theoretical validation of the search hypothesis, and its connection to the complexity of the task, are questions for further research (Section 8). Its experiments are small transformers on algorithmic tasks, with checks on Pythia and OLMo-2 early pre-training for the repetition and collapse.

A jump on the same axis appears in language-model pre-training. [[olsson2022induction]] measure the in-context learning score over training and find that it develops abruptly in a narrow window early in training, roughly 2.5 to 5 billion tokens for the large models, staying below 0.15 nats before and near 0.4 nats after. In exactly that window, induction heads form, the training loss has a bump, and the model's trajectory in the space of per-token losses pivots; a one-layer model forms no induction heads and little in-context learning. The paper presents the co-occurrence of the score and the heads as correlational and says it could be confounded, and adds interventional and ablation evidence in small attention-only models (Arguments 1, 2 and 3).

![[Induction heads form during the phase change of in-context learning]]

### Where a transition is computed exactly

The smallest settings in which the abruptness is computed rather than observed are solvable models of [[Grokking]]. In a perceptron trained on linearly separable data by gradient flow on a squared loss with $\ell_1$ and $\ell_2$ penalties, [[zunkovic2022grokking]] compute that the test error falls to zero at a finite time, with a critical exponent that depends on the data distribution at the boundary of its support: $1$ for one-dimensional exponential data and $(D+1)/2$ for uniform data on shifted balls in $D$ dimensions. The transition is second order in these models.

![[Grokking in a solvable perceptron model is a phase transition]]

A second solvable model reaches a first-order transition from the other side: [[rubin2024grokking]] analyse a one-hidden-layer network trained to equilibrium by Langevin dynamics on a teacher that mixes a linear and a cubic component, and find a posterior over its input-layer weights that becomes exactly a mixture of Gaussians in a joint scaling limit, where in the modular-algebra model the coefficient that measures the test-RMSE stays constant until the effective interaction crosses a critical value and then falls. The authors state that this limit washes out the generalization gap of grokking; for finite data sets, away from the limit, the paper reports numerically that the test loss stays flat and then drops at the transition (Fig. 5).

![[First-order phase transition at the grokking transition]]

Both models are idealisations, and both are about grokking — the delay of generalization after the training data has been fitted — rather than about an ability that appears with model scale. They show that an abrupt change in a learned solution can be a phase transition of the trained model, with an exponent or an order that can be computed; they do not show that the transitions of trained transformers have the same origin.

## What a solution would have to show

A solution to the scale part would be a derivation, from the data distribution and the architecture, of the scale at which a named ability crosses a stated threshold, together with the shape of the curve near the crossing. The results above give the shape of a metric effect but not the scale, and they give the scale of an observed jump but not a derivation of it. A solution would also have to say which of the reported jumps survive a change to a linear metric and enough test data; the metric account predicts that a jump that comes from a smooth per-token loss and is measured through a metric that requires every token correct will not, and it says nothing about a jump that survives every metric.

A solution to the training part would be a derivation of the step at which a plateau ends from the task, the architecture and the optimizer, or an experiment that predicts the step in a model that was not used to fit the prediction. The attention account measures a gradual quantity and shows that intervening on it changes the duration of the plateau, but it does not derive the duration; the induction-head account shows co-occurrence in a narrow window, with interventional and ablation evidence in small attention-only models, but not a mechanism that sets the window's location.

A solution that covers both axes would have to say whether they are one phenomenon. The two are reported in different settings and on different axes, and no cited source derives one from the other; [[gopalani2025plateau]] state that a unifying account of the loss plateau is missing, and [[wei2022emergent]] state that more work is needed to tease apart what enables scale to unlock emergent abilities (Section 5.1). A demonstration that the two have different origins would also be an answer, if it said what each origin is.

## Approaches tried

**Choice of metric** ([[schaeffer2023emergent]]) is the approach that goes furthest on the first part of the question. It derives the shape of a metric-induced jump, tests it by changing the metric on fixed outputs and by raising the resolution of the test set, and induces apparent emergent abilities in vision models by defining threshold metrics. It went as far as showing that the reported curves can be produced by the metric; it stopped short of claiming that language models cannot display emergent abilities, and it does not identify which tasks, if any, have a jump that is not a metric effect.

**The loss beside the metric** ([[wei2022emergent]]) measures cross-entropy on the same tasks and shows that it improves where the downstream metric does not. It went as far as establishing that the metric hides an improvement in the log-likelihood; it stopped without explaining why the metric is emergent or predicting the scale, as its authors state.

**The attention map and the early implicit bias** ([[gopalani2025plateau]]) is a detailed account of a training-time plateau. It identifies a partial solution, a repetition bias and a representation collapse during the plateau, measures a gradual increase in the attention map's progress towards the optimal pattern, and shows by intervention that biasing the attention map changes the duration of the plateau and the severity of the degenerate behaviour. It stopped at small transformers on algorithmic tasks and at a hypothesis, not a derivation, of the drop time; the paper says a rigorous validation of the search hypothesis is future work.

**Circuit formation** ([[olsson2022induction]]) locates the jump in a narrow training window in which induction heads form, the loss bumps and the model's trajectory pivots, with a one-layer model as the exception that forms no induction heads and little in-context learning. It went as far as a tight co-occurrence across dozens of models of different sizes and datasets, together with interventional and ablation evidence in small attention-only models; it says the co-occurrence alone is correlational and could be confounded, and it does not say what sets the window.

**Solvable phase transitions** ([[zunkovic2022grokking]], [[rubin2024grokking]]) compute the transition in models that can be solved: a critical exponent of the test error in a perceptron, and a first-order transition of the posterior in a one-hidden-layer network in a joint scaling limit. They went as far as exact exponents and an order of the transition; they stopped at idealised models, and neither derives the transition of a trained transformer.
