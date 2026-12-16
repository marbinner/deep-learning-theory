---
type: open-problem
summary: "What supervision and training-time loop budget make a looped transformer learn an update that stays accurate, without overthinking, beyond its training iterations?"
home: "[[Open problems]]"
prerequisites: ["[[Looped transformers]]", "[[Length generalization (definition)]]"]
status: open
review: draft
---

> [!open]
> Which training objective and which number of training loops make a [[Looped transformer (definition)|looped transformer]] learn an update that remains accurate, and does not degrade into overthinking, when it is run for more iterations than it saw in training?

## The question

A [[Looped transformers|looped transformer]] applies one shared transformer block again and again, so the block's weights are the same at every iteration; the state it carries, and in some variants an iteration embedding, distinguishes one step from the next. That makes the number of loops a dial that can be turned at training time and again at evaluation time. The question is how training should set that dial and what it should supervise, so that extra iterations at evaluation continue to make progress instead of diverging, stalling, or corrupting an answer that was already right.

Three choices are entangled in the experiments. The **objective** may score only the final answer, as [[Outcome-only supervision|outcome-only supervision]] does, or it may add losses at intermediate loop outputs, or average over a window of loops. The **training loop budget** is the number of loops unrolled while the weights are learned; it controls how much computation the learned update must account for. And the **evaluation horizon** is the number of loops, or the length of the input that determines the number of loops, at which the trained model is run. The question asks for the relation between these choices and the update that training selects: when does one iteration implement one well-defined step of a task, when does it pack several steps, when does a fixed point stay stable, and when does additional iteration become harmful?

No paper cited on this page states the question as one precise conjecture, and the wiki holds no conjecture that states it. What is missing for a precise statement is a common measure of "the update stays accurate beyond training": the results below measure a fixed-point error on in-context regression, a decreasing loss with evaluation loops, per-token accuracy on a solved prefix, exact-match accuracy at longer input lengths, or probe-decoded intermediate states, and these are not the same quantity. They also span different tasks, architectures, and definitions of training loop budget, so a statement that identifies the mechanism in one setting is not yet a statement about looped transformers in general.

## What is known

The existing evidence splits into four groups: whether a learned update keeps improving when run beyond training; how the training loop budget sets the pace and the failure of that update; how supervision changes what a loop computes; and the mechanisms and limits that appear when the horizon is pushed far.

### Running past the training loop count

The first group asks whether a trained looped transformer continues to improve when the number of loops at evaluation is larger than the number used in training.

![[Looped training length-generalizes on algorithmic reasoning tasks]]

![[A looped transformer with input injection finds a stable fixed point beyond its training loops]]

![[A trained looped transformer keeps improving its loss with more test loops]]

These statements test additional evaluation loops on different tasks and measures. [[fan2025]] ties the training supervision depth to the input length and injects the input at every loop, while [[yang2024looped]] averages the loss over the last loops of a fixed rollout and compares input injection with plain weight tying. [[gatmiry2024looped]] studies a linear looped transformer on Gaussian in-context regression, where the theoretical characterization in the paper note applies to a linear model; its experiments test both the training input distribution and prompts with a different input covariance. The theoretical characterization is restricted to linear attention, Gaussian inputs and squared loss, and the statement above reports loss curves rather than a general guarantee.

### The training loop budget as a control on progress

The second group varies the number of loops used during training and measures either the speed of a decoded computation frontier or the effect of running more loops at evaluation.

![[The training loop budget sets the speed of the computation frontier]]

![[Extra test-time loops first rescue unfinished prefixes and then erode solved ones]]

![[Outcome-only training with more loops improves out-of-distribution accuracy after in-distribution saturation]]

The first two statements vary the loop budget or test-time loops on group prefix products, where intermediate states are decoded with the shared readout; the third varies the training loop count on a four-hop induction task under outcome-only supervision. They differ in task, measure, and whether the same checkpoint is continued. They are on different task families and use different quantities.

### What one loop computes, and what supervision selects

The third group asks whether weight sharing forces a single algorithm to be repeated identically at every loop, and how the supervision of intermediate loop outputs changes what the shared block does.

![[Final-only and stepwise supervision change the computation and steering of a looped transformer]]

![[Looped transformers pack several hops into an iteration when the iteration budget is short]]

![[At matched effective depth a looped transformer solves permutation traversal where an untied transformer does not]]

These statements ask what one loop computes and how supervision of intermediate loop outputs changes it. [[wu2026shared]] trains matched pairs of graph-walk models that differ in whether intermediate loop outputs receive a loss, [[sesodia2026inside]] probes intermediate hops under different iteration budgets on permutation traversal, and the same paper compares tied and untied models at matched effective depth. The two papers use different tasks and probes.

### Mechanisms and limits beyond the training horizon

The fourth group studies why extrapolation eventually fails and whether successful extrapolation is faithful to the intended step-by-step computation.

![[Final-answer supervision yields distinct length-generalizing mechanisms that degrade at extreme depth]]

[[liang2026beyond]] compares two complete looped-transformer configurations under final-answer supervision and is the page's evidence on mechanisms, failure at extreme depth and faithfulness. Its two configurations differ in several architectural and training choices at once, so the comparison is between complete recipes rather than a one-factor ablation. The tasks, models and interventions differ between that study and the overthinking measurement above from [[zhang2026recurrence]]: [[liang2026beyond]] studies sequential composition tasks with mechanistic interventions on two complete configurations, while [[zhang2026recurrence]] studies group prefix products and decodes a prefix frontier with the shared readout.

## What a solution would have to show

A complete answer would have to connect the training choices to the map that the shared block learns and then to the behavior of that map under iteration. Stated as a target for a proof or a controlled experiment, it would show at least the following.

1. **A positive extrapolation criterion.** For a looped transformer trained under a stated objective and loop budget, give conditions on the learned update and on the task under which the error at evaluation loop $k$ stays bounded, or keeps decreasing, for $k$ beyond the training loop count. The statement above from [[gatmiry2024looped]] is empirical; the theoretical characterization in that paper's note is restricted to a linear self-attention model with Gaussian inputs and squared loss. For nonlinear attention, an open question is whether such a criterion can be phrased as a property of the state map, such as local attractivity, input dependence and geometric robustness of its fixed points, and whether the objective and loop budget produce a map with that property. None of the statements above gives such a condition for a trained nonlinear transformer.

2. **A separation of the roles of objective, training loop budget and evaluation horizon.** The statements vary these factors on different tasks and sometimes at once. The page's own suggested experiment is a controlled family that crosses training and evaluation loop counts independently and matches total loss and gradient scale between final-only and stepwise or truncated objectives; it would separate which observed effect is caused by the objective and which by the budget. The matched-weight continuation of [[zhang2026recurrence]] is a first step for the budget on one task. [[wu2026shared]] reports that its paired objectives do not match total loss or gradient scale (Appendix E.1).

3. **A criterion for the number of task steps per loop.** The statements above from [[sesodia2026inside]], [[wu2026shared]] and [[zhang2026recurrence]] measure the amount of progress per loop against the training budget and the supervision. A solution would predict the rate of progress per loop from those choices and from the task algebra, and would distinguish genuine iterative execution from parallel composition or shortcut structure inside one loop.

4. **An account of degradation and overthinking.** The long-horizon failures recorded in the statements above from [[liang2026beyond]] and [[zhang2026recurrence]] have to be predicted rather than observed post hoc: when does an iteration stop improving the state, when does it begin corrupting a solved prefix, and which properties of the represented states explain the collapse? A proof or experiment should identify an operating range and what sets its end.

5. **Evidence that extrapolation is not a shortcut.** Final accuracy alone does not establish that a model executes the intended step-by-step computation beyond the training horizon; the statement above from [[liang2026beyond]] makes that distinction. A solution should use intermediate-state interventions or probes to show that the learned recurrence actually executes the claimed computation, not merely that accuracy stays high on a benchmark.

6. **A theory for the nonlinear case.** The theory of [[gatmiry2024looped]] is a minimization result for linear self-attention with Gaussian inputs and squared loss; the theory of [[xue2026beyond]] studies self-iteration over hypothesis classes, with a concrete example for a reduced-weight one-layer linear self-attention model (Theorem 3.3). Neither proves that gradient descent on a nonlinear looped transformer with a final-answer or intermediate-loop loss learns a stable iterative algorithm, nor characterizes the out-of-distribution gains for a nonlinear trained transformer. Closing the question needs results at that level.

What the present statements leave out is also part of the problem: they report single synthetic task families or small sets of archived checkpoints, few seeds, and in several cases no reported optimizer or initialization; they measure different quantities; and some comparisons change more than one factor of the training recipe at a time.

## Approaches tried

- **Step-dependent and multi-loop losses with input injection.** [[fan2025]] trains a looped transformer with step-dependent supervision at the number of steps the task needs, and [[yang2024looped]] trains with a truncated loss over the last loops and input injection at every iteration. The statements embedded above record what these recipes yield on their tasks. The approach stops at synthetic tasks and hyperparameter choice: [[yang2024looped]] reports that the loop count and loss window must be chosen for the task and documents the limits of the resulting model, while [[fan2025]] needs the ground-truth step count during training.
- **Theory for linear looped transformers in in-context regression.** [[gatmiry2024looped]] analyzes a linear looped transformer on Gaussian in-context regression and tests extra evaluation loops empirically. The approach stops at linear attention, Gaussian prompts and squared loss; the empirical section inherits its setup from an earlier codebase and does not report the optimizer or initialization.
- **Training-budget sweeps and matched-weight continuation.** [[zhang2026recurrence]] varies the loop budget across a wide range of demands, decodes the computation frontier at every intermediate loop, and forks identical checkpoints to change the loop budget causally; the same paper measures extra test-time loops. The approach stops at a single clean proportional relation on one group, with the source reporting that other task algebras do not establish the same relation, and at archived checkpoints with limited seeds and threshold conventions.
- **Comparing final-only with stepwise or intermediate supervision.** [[wu2026shared]] trains matched graph-walk pairs whose only difference is the addition of intermediate-loop losses, and [[sesodia2026inside]] trains an untied transformer with auxiliary intermediate-layer loss (as well as at a lower learning rate). The statements above record the resulting differences. The approach stops at a small number of seeds and tasks, and the matched graph-walk pair does not normalize the total loss or gradient scale across the two objectives.
- **Scaling the training loop count under outcome-only supervision.** [[xue2026beyond]] trains looped transformers at increasing loop counts on one synthetic task and pairs the experiment with a learning-theoretic account of self-iteration. The approach stops at one four-hop synthetic task for the transformer experiments and a hypothesis-class theory whose concrete example is a reduced-weight one-layer linear self-attention model rather than the trained nonlinear looped transformer.
- **Mechanistic dissection of the learned recurrence.** [[sesodia2026inside]] uses linear probes, the logit lens and activation patching to read intermediate states and compare tied with untied transformers at matched effective depth; [[liang2026beyond]] uses attention analysis, intermediate-state decoding and causal interventions on two looped configurations. The statements above record the mechanisms and limits these analyses find. Both papers state limits of scope: [[sesodia2026inside]] tests a single synthetic task and probes four configurations, leaving open whether the staircase survives on other tasks (Sections 6 and 7); [[liang2026beyond]] compares two complete configurations that differ in several choices and reports replication across independently trained task configurations but not random training seeds (Appendices A.3 and J.2).
