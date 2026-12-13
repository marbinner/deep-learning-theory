---
type: concept
summary: "The argument that a reported jump in a language model's ability can be produced by the metric that scores it, while the model's own error falls smoothly."
home: "[[Scale and emergence]]"
prerequisites: ["[[Emergent capabilities]]", "[[Neural scaling laws]]"]
frameworks: []
models: []
explains: []
status: contested
review: draft
---

> [!claim]
> For a fixed task and a fixed model family, a sharp and unpredictable rise in a reported score can be produced by the choice of a metric that is nonlinear or discontinuous in the model's per-token error, together with a test set too small to resolve the error of the smaller models, while the per-token error itself falls smoothly with scale; this does not show that no ability ever emerges.

**Emergence as a metric artifact** is the account of [[Emergent ability|emergent abilities]] given by [[schaeffer2023emergent]]: the sharpness that makes an ability look emergent is a property of the measurement, not of the models. A task is scored by a metric, and a metric is a function of the outputs; when that function is nonlinear or discontinuous in the probability that the model gets a token right, a smooth improvement in the model is reported as a jump, and a test set that is too small to resolve a small error reports zero ability where there is some. The account is set against the explanations that take the jump to be in the model: the paper's Related Work contrasts its own with the piece-wise power-law account of Caballero et al., under which emergent abilities are real caused by a change in the governing power law, and with the account of Michaud et al., under which they may be real under strong data assumptions (Section 6). The authors state its limits themselves: nothing in their paper should be interpreted as claiming that large language models cannot display emergent abilities (Section 7).

## Intuition

Take one model family and one task, and let $R(p)$ be its per-token test loss at $p$ parameters. Two things are usually reported about such a family: the loss falls as the family grows, which is the regularity of [[Neural scaling laws]], and the score on the task's metric stays near zero and then rises, which is what [[Emergent ability]] calls an emergent ability. The two reports are of different quantities. The loss is an average over tokens; the metric is a score per target, and for many tasks it is a score per *whole* target — the answer is right or it is wrong.

A metric of that kind compounds. If getting one token right has probability $\exp(-R(p))$, then getting a target of $T$ tokens all right has probability $\exp(-T R(p))$ under the approximation that the tokens are scored independently, and the factor $T$ sits in the exponent. A loss that falls by a fixed fraction over a range of $p$ therefore moves the score of a long target from near $0$ to near $1$ over a narrower range of $p$ the longer the target is: on a plot against scale the rise is steeper, and if the models tested are few and spaced widely it looks like a threshold. A metric that grows *linearly* in the per-token error, such as token edit distance, has no exponent to sharpen it, and the same outputs then improve smoothly.

The same happens at the level of a single number rather than a curve. A metric that is discontinuous — one that returns $1$ when the highest probability mass is on the correct option and $0$ otherwise, say — reports the same value for every model whose best option is wrong, however nearly right it was; a metric that is continuous reports the difference. And a test set of $N$ targets resolves a score in steps of $1/N$: a model whose true score is a hundredth of a percent above chance is measured as zero if $N$ is small, so the plateau at chance can be a limit of the measurement. [[schaeffer2023emergent]] name the three factors together: a metric that nonlinearly or discontinuously scales the per-token error rate, insufficient resolution to estimate the performance of the smaller models, and insufficient sampling of the larger models (Section 2).

None of this says that the models do not improve. It says that the reported shape of the improvement is a property of the pair (metric, test set), and that the shape can be changed without changing a single model: on the same outputs, accuracy on four-digit addition jumps and token edit distance on those same outputs does not.

## The smallest model that shows it

The smallest setting is arithmetic with the metric of the source's derivation, and it needs no trained network at all — only a per-token error that falls with scale. Suppose a family has per-token test loss

$$R(p) = c\,p^{-\alpha}$$

with $c > 0$ and $\alpha > 0$, so that the probability of getting one token of the target right is $\exp(-c\,p^{-\alpha})$, and suppose the tokens are scored independently. A metric that requires every token of a $T$-token target to be correct then reports $\exp(-T c\, p^{-\alpha})$, and a metric that counts wrong tokens reports $T\bigl(1 - \exp(-c\,p^{-\alpha})\bigr)$.

The two curves differ in one place and it is the place that matters. At $p$ where $c\,p^{-\alpha} = 1$, the first is $\exp(-T)$: for $T = 1$ it is $0.37$, for $T = 5$ it is $0.0067$, and for $T = 20$ it is $2\cdot 10^{-9}$. The second is $T(1 - \mathrm{e}^{-1}) = 0.63\,T$ at the same $p$, whatever the scale: it is large because the target is long, and it moves smoothly. So the same family, the same per-token loss and the same outputs give, under the first metric, a rise confined to a narrow range of $p$ that narrows as $T$ grows, and under the second, a curve with no rise at all. The threshold that a reader sees in the first is at the scale where $c\,p^{-\alpha}$ crosses $1/T$, which is a statement about $c$, $\alpha$ and $T$ — not about what the model computes. The derivation this example walks through is kept as the result [[A metric that requires every token correct turns a smooth loss into a sharp jump]], which the next section states in full.

Two things in this example are approximations, and the source says both. The independence of the tokens is not true, and the source notes that the approximation still yields results qualitatively matching the reported emergence claims (Section 2, footnote 1); and the power law is a case the source writes down for illustration, not a form it requires. What the example shows is therefore conditional: *if* the per-token loss falls smoothly, *then* a metric that needs every token correct reports a jump, and the size of the target sets how sharp.

## Formal statement

The derivation above is a statement of [[schaeffer2023emergent]] under the condition that it states, and the wiki keeps it as one result note with its conditions recorded:

![[A metric that requires every token correct turns a smooth loss into a sharp jump]]

The condition is the [[Power-law scaling of the per-token test loss|power-law fall of the per-token test loss]], and the result is `rigor: heuristic` for two reasons the source gives: the functional form is an illustration rather than a requirement, and the independence of the token errors is false. The statement is about a metric applied to given outputs, so it holds whatever the data, the architecture, the initialization, the objective and the algorithm are — which is why it can be tested by changing nothing but the metric.

The account makes three predictions, which are the reason it is more than a restatement (Section 3 of [[schaeffer2023emergent]]):

1. changing a nonlinear or discontinuous metric to a linear or continuous one, on the same outputs, removes the jump;
2. raising the resolution of the measurement by generating more test data reveals smooth above-chance improvement of the smaller models even under the nonlinear metric;
3. the target length affects the score predictably — approximately geometrically under accuracy, approximately quasi-linearly under token edit distance — whatever the metric.

## Evidence and limits

The three predictions were tested on fixed model outputs, not on re-trained models: the paper's own statement is that changing the metric while keeping the models' outputs fixed shows that the source of the jump is the metric, not the outputs (Section 3).

On two arithmetic tasks of the publicly queryable InstructGPT/GPT-3 family, accuracy on targets of four and five digits shows a jump, and token edit distance on the same outputs shows a smooth improvement with scale; with more test data, every model in the family, including the smallest, has above-chance accuracy, and accuracy falls approximately geometrically with the target length as the derivation predicts.

![[Arithmetic emergence disappears under token edit distance and better statistics]]

In a meta-analysis of the published BIG-Bench results, the claimed emergent abilities appear under at most $5$ of the $39$ preferred metrics by the emergence score, and under $4$ of them by the hand-annotated task–metric–model-family triplets, with two of them — Multiple Choice Grade and Exact String Match, the discontinuous and the nonlinear one — accounting for more than $92\%$ of the claims; on the [[LaMDA]] family the abilities measured under Multiple Choice Grade disappear under the continuous Brier Score on the same tasks.

![[Claimed emergent abilities appear under at most five BIG-Bench metrics]]

The account also shows how a metric can produce a jump in a domain where, to the best of the authors' knowledge, no abrupt transition had been observed: on vision tasks, with a threshold metric of their own definition. A shallow nonlinear autoencoder on [[CIFAR-100]] whose reconstruction error falls smoothly shows a sharp ability under a metric that counts the inputs reconstructed below a threshold.

![[A threshold metric induces an apparent emergent reconstruction ability in a shallow autoencoder]]

The other side of the same curve is the loss, measured in [[wei2022emergent]] alone. On six emergent few-shot BIG-Bench tasks the cross-entropy loss of the pre-trained models falls at scales where the downstream metric is near random, so the metric hides an improvement that the loss already shows; [[wei2022emergent]] read this as showing that the log-likelihood improvement can be masked by the metric, and add that the analysis does not explain why the metric is emergent or predict the scale at which it rises. [[schaeffer2023emergent]] measure no cross-entropy loss on these tasks; its own analyses are the arithmetic tasks and the BIG-Bench meta-analysis.

![[Cross-entropy loss improves where the downstream metric stays at chance]]

And the curves that prompted the account are not all of one kind. [[wei2022emergent]] report eight few-shot tasks, across five model families, on which performance is near chance for orders of magnitude of training compute and then rises to well above chance — including tasks scored by accuracy rather than by exact match — and the jump is not a property of the task alone: [[PaLM]] 62B is above random on fourteen BIG-Bench tasks where GPT-3 175B and [[LaMDA]] 137B are near random, with fewer parameters and less training compute.

![[Eight few-shot tasks jump from chance to above random with scale]]

Four limits are the ones the sources themselves state.

- **The derivation is conditional and approximate.** It is stated under a power law that the source uses for illustration, and under an independence of token errors that the source says is false (Section 2).
- **The tests cover the tasks that were tried.** The arithmetic analysis is two tasks of one publicly queryable family; other families are analysed only through their published results, and the meta-analysis scores task–metric–model-family triplets of BIG-Bench rather than re-running models.
- **Partial credit is not a complete explanation, on the evidence of [[wei2022emergent]].** The authors of that paper write that metrics which give no partial credit are "at best an incomplete explanation, because emergent abilities are still observed on many classification tasks" (Section 5.1), and they report that on three generative BIG-Bench tasks the emergent behaviour appears under every BIG-Bench metric they measure, including those that award partial credit (Appendix A.2). Their loss analysis does not predict the scale at which a metric rises.
- **The authors disclaim the strong reading.** [[schaeffer2023emergent]] state that nothing in their paper should be interpreted as claiming that large language models cannot display emergent abilities, and that their message is that the previously claimed abilities might likely be a mirage induced by the analyses (Section 7). What the paper does not do is identify a task whose jump is *not* a metric effect, so the account leaves that question where it was.

The paper adds one caution of its own that is about the meta-analysis rather than about metrics: emergence claims in BIG-Bench are made over at least $220$ tasks, about $40$ metrics per task and about $10$ model families, so about $10^6$ task–metric–model-family triplets, and some sharp curves are to be expected by chance without any metric effect (Section 7).

## Relation to other ideas

This wiki divides the question into two halves, and the account speaks to the first: whether a reported jump is in the model at all, the question that [[Origin of abrupt capability transitions]] collects. On the tasks it tests, the jump is produced by the metric; the paper neither answers nor addresses the second half — what sets the scale or the training step at which a transition that *is* in the model happens. The paper itself claims to answer only the first question: it presents its account as an alternative explanation for claimed emergent abilities (Section 7), and its Related Work sets it against accounts that take the abilities to be real (Section 6).

It is not the same as the sharp changes of [[Phase transitions in learning]], which are changes in the state of a trained model, computed in solvable models, with an exponent or an order; a metric artifact is a change in the number that a benchmark reports, with the model held fixed. The two can occur together, and [[Grokking]] and [[Abrupt transitions in training]] are about the second kind of change on the axis of training time rather than of scale. [[schaeffer2023emergent]] itself makes none of these comparisons; the paragraph is the wiki's own reading, kept because the phenomenon pages link the two subjects.

The account also takes its premise from [[Neural scaling laws]]: that the per-token loss of a family falls smoothly and predictably with size (Section 2). [[wei2023inverse]] report tasks whose scaling is U-shaped rather than monotone. [[schaeffer2023emergent]] does not consider such tasks and says nothing about whether its account predicts or explains them; that U-shaped scaling is a scaling the metric account neither predicts nor explains is this wiki's inference, kept because the two subjects sit on one hub page.
