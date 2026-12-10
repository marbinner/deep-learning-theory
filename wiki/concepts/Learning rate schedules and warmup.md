---
type: concept
summary: "Why starting with small steps and decaying them later helps."
home: "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The standard schedule starts the learning rate small, raises it over a warmup phase and then lets it decay. In the experiments recorded here a Post-LN transformer trains poorly without the warmup, with Adam and with SGD alike, and a cosine decay to a tenth of the peak over the length of the run gives a lower final loss than a smaller decay or a longer cycle.

**Learning rate schedules and warmup** are the rules that set the learning rate $\eta$ as a function of the step $t$ rather than holding it fixed. The two parts of the standard recipe are a [[Linear warmup|warmup]], in which the rate starts at or near zero and rises to its maximum over a set number of steps, and a decay, in which the rate falls afterwards — linearly, as an inverse square root, or along a cosine. The recipe is the standard of the transformer era: [[vaswani2017attention]] train the original transformer with Adam under a schedule that warms up linearly for 4000 steps and then decays as the inverse square root of the step number (Eq. 3); [[devlin2019bert]] pre-train BERT with a 10,000-step warmup and a linear decay; [[raffel2020exploring]] pre-train T5 with an "inverse square root" schedule $1/\sqrt{\max(n,k)}$ with $k = 10^{4}$ warm-up steps, which holds the rate constant at 0.01 for the first $10^{4}$ steps and decays it afterwards; and [[hoffmann2022training]] train their language models with a cosine cycle that decays the rate tenfold over the run. What the schedule is for is a separate question from what it is: [[xiong2020layer]] show that for the Post-LN transformer the warmup is not a convenience but a necessity, and [[liu2020understanding]] give an account of why, while [[smith2018decay]] read the decay as annealing the noise of the trajectory.

## Intuition

The step of [[Stochastic gradient descent|stochastic gradient descent]] at parameters $\theta_t$ is $\eta$ times a noisy estimate of the gradient. The two reasons a fixed $\eta$ is wrong are the ones the cited papers give, each in its own words: [[smith2018decay]] measure the noise of the trajectory with the noise scale $g \approx \varepsilon N/B$ — the learning rate $\varepsilon$ over the batch size $B$, times the training-set size $N$ — and show that decaying the learning rate lowers the noise scale just as increasing the batch size does, which is why their large-batch runs match the curves of the decaying-rate runs they replace; and [[xiong2020layer]] prove that at initialization the gradient of the last layer of the Post-LN transformer is bounded by $d\sqrt{\log d}$, independently of the depth $L$ (their Theorem 1, under a boundedness condition on the hidden states), and [[liu2020understanding]] show that the variance of the output change of a Post-LN transformer at initialization grows with the number of layers $N$ (their Theorem 2 with Corollary 2, verified empirically). Neither paper states the two-part argument as the reading the wiki puts on them, and neither proves that the schedule is the right response: [[xiong2020layer]] say they hypothesize that the gradient scale is one of the reasons the Post-LN transformer needs careful learning rate scheduling, and [[liu2020understanding]] say they conjecture that the large output shift of Post-LN results in unstable training.

> [!notation]
> - $\varepsilon$ — the learning rate in the noise scale of [[smith2018decay]]; the wiki writes the learning rate $\eta$.
> - $N$ — the size of the training set in the noise scale of [[smith2018decay]]; the wiki writes the number of training examples $n$.

The scale side is what [[xiong2020layer]] and [[liu2020understanding]] measure at initialization: [[xiong2020layer]] prove that the gradient of the last layer of the Post-LN transformer is bounded by $d\sqrt{\log d}$, independently of the depth $L$ (their Theorem 1, under a boundedness condition on the hidden states), and say they hypothesize that this gradient scale is one of the reasons the Post-LN transformer needs a careful learning rate scheduling, with the warmup stage the practical response; [[liu2020understanding]] show that the variance of the output change of a Post-LN transformer at initialization grows with the number of layers $N$ (their Theorem 2 with Corollary 2, verified empirically), say they conjecture that the large output shift results in unstable training, attribute the need for warmup with Adam to the unstable adaptive learning rates in the early stage of training, and report that a small learning rate at initialization helps to alleviate that output shift. A step of size $\eta$ is stable only while the sharpness — the largest eigenvalue of the Hessian — stays below $2/\eta$, above which it diverges along the top eigenvector ([[Edge of stability]], [[Gradient descent diverges on a quadratic above the stability threshold]]); this is the wiki's reading that connects the papers' measurements to the schedules, not a claim the papers make.

The decay has its own logic in this picture. Late in training the iterate is near a minimum, the gradient is small and the noise dominates; a large rate keeps the iterate bouncing around the minimum instead of settling, which is the reading [[smith2018decay]] give of their Equation 2: the learning rate must decay "sufficiently quickly that we converge to the minimum, rather than bouncing around it due to gradient noise". Decaying the rate lowers the noise scale and lets the iterate converge — which is what [[smith2018decay]] measure, and what the cosine schedule of [[loshchilov2017sgdr]] brings about by a different route: the cosine function itself falls fastest in the middle of the cycle and is flat at both ends, a property the [[Cosine decay]] note derives from the schedule's formula rather than one the SGDR paper states.

> [!intuition] The rate is a budget, spent early and saved late
> The warmup and the decay spend the same budget in opposite directions. The warmup keeps the step small while the curvature and the noise at initialization are large, and the decay keeps it small while the iterate is close to the minimum and the noise is all that is left. What neither part does is speed up the middle of the run, where the rate can be at its maximum; that the landscape is well conditioned there is the wiki's reading, not a measurement any of the cited papers reports.

## The smallest model that shows it

The wiki holds no exact model of a learning-rate schedule, and no source gives one: the claims above are measurements on transformers and on image classifiers, and the accounts of why they hold are hypotheses supported by gradient measurements. What can be written down is the mechanism each account rests on, in the smallest setting where it is visible.

Take the noisy gradient model of [[smith2018decay]]: the parameters follow a diffusion in which the learning rate $\varepsilon$ and the batch size $B$ enter only through the noise scale $g \approx \varepsilon N/B$, with $N$ the training-set size. In this model the decay of the rate and the growth of the batch size are the same move: [[smith2018decay]] show that the same reduction in the noise scale is achieved at constant learning rate by increasing the batch size, which is what their batch-size schedules do in place of the decaying rates they replace. The stability side is the quadratic of [[Gradient descent diverges on a quadratic above the stability threshold]]: a step of size $\eta$ on a direction of curvature $\lambda$ diverges when $\eta \lambda > 2$, and below that threshold the step does not diverge along that direction; the claim that a schedule that starts below this bound and rises is therefore stable at initialization is the wiki's reading of the two together, not a statement either source makes.

![[Without warmup a Post-LN transformer trains poorly with Adam and with SGD]]

![[A schedule that decays the learning rate to a tenth of its peak over the training run gives the best final loss]]

## Formal statement

![[Linear warmup]]

![[Cosine decay]]

![[Without warmup a Post-LN transformer trains poorly with Adam and with SGD]]

![[A schedule that decays the learning rate to a tenth of its peak over the training run gives the best final loss]]

## Evidence and limits

The evidence for the warmup is a measurement on the Post-LN transformer, on IWSLT 2014 German-English in the paper's Section 3.2 and on WMT 2014 En-De and BERT pre-training in its Section 4. [[xiong2020layer]] show that this model trains poorly without warmup — 8.45 BLEU with Adam against around 34 with it, and just above zero with SGD in 15 epochs — and that the result is sensitive to the length of the warmup. [[liu2020understanding]] push the same point further: extending the warmup from 8 thousand to 32 thousand updates does not rescue an 18-layer Post-LN transformer, so warmup alone cannot neutralize the instability of the architecture; their account attributes the difficulty to the output shift at initialization, whose variance grows with depth for Post-LN ($O(N)$) and logarithmically for Pre-LN ($O(\log N)$). The warmup is also not specific to adaptive optimizers: both papers report that it helps plain SGD too.

The evidence for the decay is a measurement on a different model class. [[smith2018decay]] show on CIFAR-10 and ImageNet that increasing the batch size at constant learning rate reproduces the curves of the decaying-rate schedules they replace, which is the noise-scale reading of the decay; [[hoffmann2022training]] show on hundreds of language models that the cosine cycle that decays tenfold over the run gives the best final loss, that decaying less is clearly worse, and that a cycle more than 25% longer than the run is clearly worse. [[goyal2017accurate]] add the large-batch side: at a minibatch size of 8k on ImageNet, a gradual warmup that ramps the rate linearly over 5 epochs matches the training curve of the small-batch baseline after about 20 epochs, while no warmup costs about 1.2% validation error and a constant warmup makes the error spike on the transition.

What is not established is why each part works. The accounts — the noise scale, the gradient scale at initialization, the output shift — are hypotheses supported by measurements, not theorems about schedules: [[xiong2020layer]] prove a bound on the gradient at initialization, not that the warmup is the right response to it, and [[liu2020understanding]] say they conjecture that the large output shift of Post-LN results in unstable training. The schedules themselves are tied to the settings in which they were measured: the warmup lengths and decay shapes above are the choices of the papers that report them, and none of the sources proves that one schedule is optimal for a given model. [[mccandlish2018empirical]] note that their theoretical treatment of the critical batch size ignored issues such as the relationship between early and late training and the necessity of a warmup period.

## Relation to other ideas

The schedule is read through the noise scale on [[Batch size and learning rate scaling]]: the ratio of learning rate to batch size is what sets the noise of the trajectory, and the decay of the rate and the growth of the batch size are the same move, as [[smith2018decay]] measure. The stability side is the [[Edge of stability]] and [[Progressive sharpening]] of [[Sharpness]]: this is the wiki's reading that connects the papers' measurements to the schedules — the warmup keeps the step below the threshold $2/\eta$ at initialization, where the curvature is large, and the [[Catapult mechanism]] is what happens when it does not — not a claim any of the cited papers makes. [[Maximal update parametrization]] is the scaling in which the update at initialization is of constant size as the width grows, which is the same question — what size of step is right at initialization — asked of the parametrization instead of the schedule. [[mccandlish2018empirical]] note that large batch sizes may require a warmup period or an unusual learning rate schedule to be effective.