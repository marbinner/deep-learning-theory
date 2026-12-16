---
type: concept
summary: "The batch size beyond which larger batches stop reducing the number of steps: the tradeoff between the examples and the steps that reach a fixed loss turns there, and in language model pre-training it grows with the data size."
home: "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent]]"]
frameworks: []
models: ["[[Linear regression]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Training to a fixed target loss, the number of examples processed and the number of optimization steps trade off along a hyperbola, and the critical batch size is the point where the trade turns: below it, doubling the batch roughly halves the steps; above it, a larger batch needs markedly more examples for a marginal reduction of the steps. In the measurements recorded here the critical batch size grows as a power of the number of training tokens, nearly independently of the model size; a least-squares analysis gives a power law of the same kind for one algorithm on one solvable model, and the source does not derive the measured exponent from it.

**Critical batch size** is the batch size beyond which increasing the batch stops buying progress in the number of optimization steps it takes to reach a fixed target loss. It matters because the batch size is the one knob that trades wall-clock time against total compute in distributed training: a large batch splits across many workers and takes fewer steps, but each step reads more data, and past a point the extra data buys nothing. The idea comes from [[mccandlish2018empirical]], who defined it as the ratio of the fewest examples to the fewest steps that reach a loss and measured it on eight tasks, from an SVHN autoencoder to a 5v5 Dota agent; [[zhang2024does]] measured it on transformer language models from 85M to 1.2B parameters, and through controlled comparisons at a fixed data size and at a fixed model size found that it scales with the data size rather than the model size; the paper supports the model-size half with an infinite-width argument and the data-size half with an analysis of minibatch SGD on least squares; [[merrill2025critical]] measured it directly on OLMo 1B and 7B by branched training and found that it grows over training and plateaus; [[bergsma2025power]] fitted its power law in the tokens over its fitted model scales on SlimPajama and turned it into a rule for picking the batch size at a fixed compute budget (Sections 3.3 and 4). The page defines the quantity, states what is proved and measured about it, and sets out where the evidence stops.

## Intuition

A step of [[Stochastic gradient descent|SGD]] on a batch of size $B$ moves the parameters by minus the learning rate times the average gradient on the batch. That average estimates the gradient on the whole data, and its error shrinks like $1/B$: with a small batch the steps are noisy and short progress is made per step, and with a large batch the steps are nearly along the true gradient. But the progress per step is capped — a step cannot move the parameters further than the curvature and the learning rate allow, however exact its direction — so once the batch is large enough that the gradient estimate is nearly exact, more examples per step add nothing ([[mccandlish2018empirical]], Section 2.2, Equation 2.7).

The tradeoff between the two is what the critical batch size marks. Fix a target loss. A run at batch size $B$ processes $D(B)$ examples and takes $S(B) = D(B)/B$ steps to reach it. Small batches are data-efficient but step-hungry; large batches are step-efficient but data-hungry. [[mccandlish2018empirical]] fit the pairs $\langle D, S \rangle$ across batch sizes to a hyperbola,

$$\left(\frac{S}{S_{\min}} - 1\right)\left(\frac{D}{D_{\min}} - 1\right) = 1,$$

with $D_{\min}$ the fewest examples that reach the loss and $S_{\min}$ the fewest steps, and took the critical batch size to be $B_{\mathrm{crit}} = D_{\min}/S_{\min}$: at it, reaching the loss costs exactly twice the fewest examples and twice the fewest steps, which the source calls the natural compromise between time and compute ([[mccandlish2018empirical]], Section 2.3, Equation 2.12). Below $B_{\mathrm{crit}}$ a doubling of the batch roughly halves the steps; above it the curve is flat in steps and steep in data.

Why the turning point sits where it does is a balance of errors, and [[Linear regression]] shows it. In a least-squares problem with a power-law spectrum, minibatch SGD at a fixed learning rate trades bias against variance through the ratio of the batch size to the learning rate: a larger batch reduces the variance of the step but, at a fixed step count, sees fewer examples, and the two errors balance at a batch size that grows with the number of samples ([[zhang2024does]], Theorem 3 and Corollary 2). The balancing batch size is the one that achieves the optimal excess-risk rate while minimizing the sequential runtime, and it grows with the data size.

> [!intuition] One number, two readings
> The critical batch size reads either as a batch size or as a ratio. As a batch size it is the point of the hyperbola where the trade turns; as a ratio $D_{\min}/S_{\min}$ it is the batch size at which reaching the loss costs twice the fewest examples and twice the fewest steps. Either way it is local to a target loss: the noise scale and the critical batch size change over a training run, so the critical batch size depends on the level of performance to which the model is trained ([[mccandlish2018empirical]], Sections 2.3 and 3.1).

## The smallest model that shows it

[[Linear regression]] fitted by least squares is the smallest model in which the whole tradeoff is computed. Under well-specified Gaussian inputs with a power-law spectrum and a target that aligns with the eigenvectors at a power law, the expected excess risk of the averaged iterates of minibatch SGD depends on the batch size $B$ and the learning rate $\gamma$ only through their ratio, and optimizing that bound over $(\gamma, B)$ gives the critical batch size that attains the optimal excess-risk rate with the fewest steps ([[zhang2024does]], Theorem 3 and Corollary 2): it is $1$ when the bias error dominates (the source exponent $s$ at most the capacity exponent $a$), and grows as $D^{1-a/\min\{s,2a+1\}}$ when the variance error dominates. The corollary gives a power-law growth of the critical batch size in the data size for least squares, with an exponent set by the capacity and source exponents; the transformer exponent of about $0.47$ is a separate fit (Sections 3.2 and 4.2).

The infinite-width argument covers the other half — why the critical batch size barely grows with the model size. For networks whose initialization and architecture obey the master theorem of Yang and Hu (2021), with a fixed learning-rate schedule, data ordering and batch size as the width grows, the loss at a fixed step count is the same for every width beyond some finite width, so the critical batch size is expected to stop growing with the width ([[zhang2024does]], Theorem 2).

## Formal statement

![[The critical batch size of minibatch SGD on least squares grows with the data size]]

![[The critical batch size grows with the data size and is nearly invariant in the model size]]

![[The measured critical batch size of OLMo grows over training and plateaus]]

![[The critical batch size is predicted by the gradient noise scale]]

## Evidence and limits

The evidence is of three kinds. The least-squares result is proved, on one algorithm on one solvable model: constant learning rate, one pass over the data, averaged iterates, Gaussian inputs, and power-law conditions on the covariance and on the target; its exponent is not derived from the transformer measurements, which the source fits separately — a power law of the critical batch size in the model size under compute-optimal scaling (Section 3.2) and one at a fixed data size (Section 3.3) — and states the tokens exponent $B^\star = 22.91\,D^{0.47}$ in Appendix E, at its 20%-overhead definition ([[zhang2024does]]). The transformer measurements are fits over models from 85M to 1.2B parameters, context length 512, one corpus — and the definition of the critical batch size itself varies between sources: [[mccandlish2018empirical]] and [[bergsma2025power]] take the ratio of fitted minima, [[zhang2024does]] the 20%-overhead point, and [[merrill2025critical]] the largest batch whose branch recovers its loss within a fixed window of $2$B tokens. The direct measurements on OLMo need no proxy, but they are on two models of one family, and the plateau value (around 4096 documents of 4096 tokens) is measured; the source leaves open whether its growth pattern predicts the aggregate $\sqrt{D}$ scaling of prior work (Appendix D).

Three things the evidence does not settle. First, whether the critical batch size is a property of the data or of the optimizer: the noise scale of [[mccandlish2018empirical]] predicts it at the order-of-magnitude level on the tasks that source measures, but [[merrill2025critical]] find the noise scale underestimates the directly measured critical batch size of OLMo by several orders of magnitude; the proxy rests on assumptions (SGD rather than Adam, a well-conditioned Hessian) that the source notes do not hold in large-batch language model training. Second, what the exponent depends on: [[zhang2024does]] and [[bergsma2025power]] fit close exponents ($0.47$ and $0.462$) on different setups, and [[zhang2024does]]'s Corollary 2 gives a power law whose exponent is set by the capacity and source exponents but which is not fitted to the measured one. Third, whether the growth over training continues at scale: the OLMo measurements plateau, and [[merrill2025critical]] note that whether the growth pattern predicts the aggregate $\sqrt{D}$ scaling of prior work is unclear (Appendix D).

## Relation to other ideas

- [[Batch size and learning rate scaling]] is the practice the critical batch size limits: [[merrill2025critical]] notes that the linear scaling rule of McCandlish et al. (2018) is derived for SGD and that a square-root rule is more principled for Adam (Section 2).
- [[Gradient noise scale]] is the proxy [[mccandlish2018empirical]] proposed for the critical batch size and that [[merrill2025critical]] measure it against: the simplified noise scale is computed from the gradient and its covariance, and the two agree at the order-of-magnitude level on the tasks of the first source and disagree by orders of magnitude on OLMo.
- [[Neural scaling laws]] set the stage: the critical batch size is one of the quantities that scaling laws of training efficiency must fix before the loss can be predicted at a compute budget, and [[bergsma2025power]] turn its power law into a rule for picking the batch size at a fixed compute budget.
- [[Linear regression]] is the model system in which the balance that sets the critical batch size is computed up to constant factors: the least-squares problem turns on the bias-variance balance that the critical batch size marks.
- [[Learning rate schedules and warmup]] and [[Scaling of hyperparameters]] are the neighbouring tuning problems: the batch size warmup of [[merrill2025critical]] is the schedule that follows the critical batch size as it grows over training, and [[zhang2024does]] motivate its fixed-schedule assumption with maximal update parameterization, under which hyperparameters transfer with width (Section 4.1).