---
type: open-problem
summary: "At a fixed token budget, when should a model extend one partial solution and when should it restart from the beginning?"
home: "[[Open problems]]"
prerequisites: ["[[Test-time compute scaling]]", "[[Selection with a fallible verifier]]"]
status: open
review: draft
---

> [!open]
> At a fixed budget of tokens spent on one problem, when should a language model spend the next tokens extending or revising one partial solution, and when should it discard that solution and start an independent sample from the beginning?

## The question

A deployment gives a model a fixed budget of inference tokens for one [[pass-fail problems|pass-fail problem]]. There are two ways to spend the next part of that budget. The model can go deeper: continue one reasoning trace, extend a partial derivation, or revise a previous attempt using it as context. Or it can go wider: abandon the current attempt and draw a fresh sample from the model with the option to try a different approach, then choose among the attempts with a fixed selection rule, such as [[majority voting]] or [[best-of-N sampling]] with a verifier.

The distinction is the one [[muennighoff2025s1|Muennighoff et al.]] draw between [[Sequential test-time scaling|sequential]] and parallel scaling: in sequential scaling later computation depends on earlier computation, while in parallel scaling the computations are independent ([[muennighoff2025s1]], Section 3.1). [[snell2024scaling|Snell et al.]] study the same contrast as [[Sequential revisions of a language model|sequential revisions]] versus parallel sampling ([[snell2024scaling]], Section 6). The question asks for the allocation rule between the two at a fixed budget: a rule that observes the partial solution produced so far and decides whether the next token, or the next block of tokens, belongs to extending it or to restarting.

An answer would have to specify what counts against the budget. The sources count generated candidate solutions or thinking tokens inside them; Snell et al. do not count the cost of estimating difficulty in their reported budgets ([[snell2024scaling]], Sections 3.2 and 6.2), and Muennighoff et al. report average thinking tokens for REBASE without the reward model's additional forward passes ([[muennighoff2025s1]], Section 6.2). It would also have to specify the selection rule, since the value of independent samples depends on whether a verifier can recognize a correct one ([[brown2024large]], Sections 2 and 4.1).

No paper in the wiki states this as a formal conjecture, and the wiki holds no conjecture that states it. The sources compare particular sequential and parallel procedures on particular benchmarks and models; they do not give a general policy, a condition under which the next token should extend rather than restart, or an accounting that puts both under one budget across settings. What is missing for a precise statement is a law or assumption about how the quality of a partial solution and the chance that a continuation fixes it depend on what has already been generated, together with a selection rule and a rule for charging every model call to the budget.

## What is known

Two bodies of evidence bear on the question from opposite sides. The parallel side measures how far independent breadth can carry a fixed model and where selection stops it. The sequential side measures whether training or prompting a model to refine its own attempt beats breadth in the study that sets a matched generation budget ([[snell2024scaling]], Section 6.1), compares budget-forced sequential scaling with majority voting on the base model ([[muennighoff2025s1]], Section 4.2), and measures where prompted self-correction lowers accuracy relative to the initial answer ([[huang2023correct]], Section 3.2).

### Breadth: coverage rises, selection does not keep up

For independent samples, [[brown2024large]] measures [[coverage of repeated sampling|coverage]], the fraction of problems solved by at least one sample. On five pass-fail problem sets, coverage rises with the number of samples over four orders of magnitude, and the paper reports that the relationship between coverage and the number of samples is often log-linear and can be modelled with an exponentiated power law ([[brown2024large]], Sections 2.1, 2.2 and 3.1):

![[Coverage grows nearly log-linearly with the number of samples]]

That gain assumes an oracle that knows which sample is correct. With the selection rules available on math problems, [[majority voting]] and reward-model selection stop improving after about a hundred samples while coverage keeps rising above 95% ([[brown2024large]], Sections 4.1 and 1):

![[Selection methods plateau while coverage keeps rising]]

The limit of one such rule is known for majority voting. As the number of samples grows, its accuracy converges almost surely to the accuracy of the model's most probable answer, so for a fixed model and fixed problem set breadth by voting alone has a ceiling ([[wu2025inference]], Section 3.1):

![[Majority voting converges to the model's most probable answer]]

[[brown2024large]] says that its experiments "fully isolate attempts from each other" and lists access to existing samples, particularly with verification feedback, as a possible help when generating future attempts (Section 5). The limit for majority voting in [[wu2025inference]] is proved for a fixed language model's answer distribution (Section 3.1).

### Depth: sequential revisions and budget forcing can beat breadth in specific settings

[[snell2024scaling]] tests sequential revisions directly against parallel sampling. It fine-tunes a PaLM 2-S* model to revise its own answers, then compares sampling a number of revisions in sequence with sampling the same number of attempts in parallel from the same revision model, selecting the answer with either an outcome reward model verifier or majority voting ([[snell2024scaling]], Section 6.1; Appendix I). On the 500 test problems of MATH, sequential revisions outperform parallel sampling under both selection rules ([[snell2024scaling]], Section 6.1, Figure 6):

![[Sequential revisions outperform parallel sampling at a fixed budget on MATH]]

The paper adds an important qualification. In a naive revision, around 38% of correct answers are changed into incorrect ones, so the reported gain uses selection among the sequence of revisions rather than the last revision alone ([[snell2024scaling]], Section 6.1). The revision model also had to be fine-tuned for the procedure; the paper says simply prompting existing models to correct themselves tends to be ineffective ([[snell2024scaling]], Section 6).

The balance between the two changes with difficulty. At a fixed generation budget, the paper sweeps the fraction of the budget given to sequential revisions and finds an optimal ratio that depends on the problem's difficulty bin ([[snell2024scaling]], Section 6.2, Figure 7):

![[The best split between sequential revisions and parallel samples depends on problem difficulty]]

The difficulty bins in that comparison are defined by oracle pass@1 estimated from 2048 samples per problem, or by the process reward model's average score over those samples, and the paper says the cost of that estimation is not accounted for in the reported budgets ([[snell2024scaling]], Section 3.2). The result therefore describes a setting in which the cost of estimating difficulty is not accounted for in the reported budgets.

[[muennighoff2025s1]] approaches the same contrast without fine-tuning a revision model for a separate procedure: it proposes [[Budget forcing]], a decoding intervention that enforces a maximum or minimum number of thinking tokens by appending the end-of-thinking delimiter or suppressing it and appending “Wait” ([[muennighoff2025s1]], Section 3.1). After supervised fine-tuning Qwen2.5-32B-Instruct on 1,000 reasoning traces to obtain s1-32B, budget forcing raises AIME24 accuracy with more test-time compute but flattens at six times the baseline thinking, and too-frequent suppression of the delimiter leads to repetitive loops ([[muennighoff2025s1]], Section 4.2, Figure 4):

![[Budget forcing raises s1-32B accuracy on AIME24 and flattens at six times]]

The paper compares this sequential scaling with parallel scaling on the base model. Majority voting on Qwen2.5-32B-Instruct does not catch the accuracy of s1-32B with budget forcing ([[muennighoff2025s1]], Section 4.2, Figure 4):

![[Sequential scaling with budget forcing outperforms parallel majority voting on AIME24]]

The comparison pairs s1-32B, fine-tuned on 1,000 traces with budget forcing, against majority voting on the base Qwen2.5-32B-Instruct model ([[muennighoff2025s1]], Section 4.2).

At larger sequential budgets a second limit appears. When the sequentially scaled model is prompted for up to 512 steps, 12 of the 30 AIME24 questions produce responses that exceed the context window and accuracy drops sharply; parallel majority voting or REBASE tree search on the same model complements sequential scaling ([[muennighoff2025s1]], Section 6.2, Figure 7):

![[Parallel scaling complements sequential scaling near the context window]]

The paper notes that REBASE adds a reward-model forward pass at each step that its reported token count does not include, and the appendix says the model in that figure uses step-conditional control trained on an earlier version of the data ([[muennighoff2025s1]], Section 6.2, Figure 7; Appendix E).

### What happens when the extension is only a self-correction prompt

The sequential results above rely on training a model to use earlier attempts or on a decoding intervention. When an existing model is simply prompted to review and revise its answer without oracle labels, [[huang2023correct]] finds the opposite effect on reasoning benchmarks. With [[Intrinsic self-correction]] for up to two rounds, accuracy drops for all tested models across GSM8K, CommonSenseQA and HotpotQA, and across several correction prompts ([[huang2023correct]], Sections 3.1 and 3.2):

![[Intrinsic self-correction lowers accuracy on reasoning benchmarks]]

With oracle labels deciding when to stop, accuracy improves markedly in the same setup, but the paper reads this as an oracle's performance rather than evidence that the model can judge its own reasoning ([[huang2023correct]], Section 3.2). Its answer-change analysis on GSM8K finds that GPT-3.5 keeps its initial answer 74.7% of the time, and among the changes it is more likely to turn a correct answer into an incorrect one than to fix an incorrect one ([[huang2023correct]], Section 3.3).

The paper also tests multi-agent debate, which spends several model calls on critique and revision across rounds, against self-consistency with the same number of responses. On GSM8K, debate underperforms majority voting at equal response counts ([[huang2023correct]], Section 4, Table 7):

![[Multi-agent debate does not outperform self-consistency at an equal number of responses]]

Snell et al. report sequential revisions outperforming parallel sampling with a revision model fine-tuned for the procedure and selection over the sequence ([[snell2024scaling]], Section 6.1). Muennighoff et al. compare s1-32B with budget forcing against majority voting on the base Qwen2.5-32B-Instruct model ([[muennighoff2025s1]], Section 4.2). Huang et al. report that intrinsic self-correction lowers accuracy and that multi-agent debate underperforms self-consistency at an equal number of responses ([[huang2023correct]], Sections 3.2 and 4).

### Between extending and restarting: stepping back

A model can also return to the last point where it had a choice and try another branch. This keeps the part of the solution before that point. Depth-first search on a graph is the simplest form of it, and there it is proved that a simplified transformer can learn to do it. When only the attention scores of two heads are trained and all other weights are fixed, [[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size|long enough training on one example search and its relabellings]] makes the model continue a correct search on every graph of the same size, steps back included. With more layers a transformer [[The look-ahead of a depth-first search transformer can double with each layer|can also look ahead]] before it chooses a branch, over a distance that doubles with each layer. This is a construction and not something that training was shown to find.

Neither result answers the question of this page. The search has a fixed rule, a step is either allowed or not, and there is no budget of tokens. The authors bound the length of the search only for a rule that is stronger than the one their network follows ([[ma2026transformers]], Appendix B.6). Nothing is compared with starting again.

### What the partial results leave open

Snell et al. measure a split between sequential revisions and parallel samples on one model, PaLM 2-S* on MATH, and find that the best ratio depends on question difficulty, with largely similar trends under majority selection ([[snell2024scaling]], Sections 6.2 and Appendix B); Muennighoff et al. compare budget-forced sequential scaling with majority voting on the base model on AIME24 without measuring a split ([[muennighoff2025s1]], Sections 4.1 and 4.2). The evidence does not give a general rule for a fixed budget. Snell et al.'s sequential advantage is measured with difficulty bins whose estimation cost is not charged; Muennighoff et al.'s sequential advantage compares fine-tuned s1-32B against a base-model majority-vote baseline on AIME24; Huang et al. evaluate four models but do not measure a depth-versus-breadth split; and the breadth results show that majority voting has a fixed-model limit while oracle coverage keeps rising ([[snell2024scaling]], Sections 3.2, 6.1 and 6.2; [[muennighoff2025s1]], Section 4.2; [[huang2023correct]], Section 3.1; [[wu2025inference]], Section 3.1; [[brown2024large]], Sections 2 and 4.1). None of these gives a threshold rule that says, from the partial solution and the remaining budget, whether the next unit of compute should extend it or restart.

## What a solution would have to show

A solution could take the form of a theorem, a counterexample, or a measured optimal policy. It would have to fix a class of allowed procedures and a budget accounting before it can be refuted or confirmed.

A formal answer would define a state that summarizes the current partial solution, the tokens already spent, and the remaining budget; a set of actions that either extend or revise the current solution or discard it and draw an independent solution; a selection rule that maps the resulting attempts to a single answer; and an objective such as the expected fraction of a set of pass-fail problems solved. It would then need to say which part of the setup the answer holds for: the data distribution and difficulty mix, the model architecture and its training, the initialization and objective of any revision fine-tuning, and the algorithm that maps state and budget to an action. A sharp result would bound the gain of any such policy above the best fixed rule that never restarts, or above the best rule that never extends, and exhibit a policy that reaches the bound under stated conditions on the model and verifier.

An empirical answer would need to overcome the confounds in the existing comparisons. It would compare extending and restarting at the same total token budget and with the same model, separately for cases with an exact check, a learned verifier, and majority voting; it would charge the cost of verification and of any difficulty or progress estimate to that budget; and it would report each outcome across more than one difficulty bin and benchmark. A useful measurement would also record the probability that the next continuation fixes an incorrect partial solution and the probability that it turns a correct one incorrect, since these are the quantities a threshold between extending and restarting would depend on.

Any solution would need to say how the answer depends on the selection rule. Coverage rising without a matching selection rule does not settle the policy question, because a restart can produce a correct answer that the selection rule cannot identify ([[brown2024large]], Section 4.1). The related question of what a fallible verifier can select is [[Selection with a fallible verifier]], and the related question of spreading a budget over many problems is [[Allocation of inference compute across problems]]. A solution to this page is the within-problem part of the allocation question: given the outcome so far on one problem and a fixed total budget, when does the next unit of compute buy more expected success as an extension of the current attempt than as a fresh independent draw?

## Approaches tried

- **Fine-tune a revision model and compare sequences with locked-budget parallel samples.** [[snell2024scaling]] trains PaLM 2-S* to revise up to four previous answers, compares N revisions with N parallel attempts from the same model under verifier and majority selection, and sweeps the ratio of revisions to parallel samples across difficulty bins (Sections 6.1 and 6.2). It went as far as showing that sequential revisions beat parallel sampling on MATH and that the best ratio depends on difficulty; it stopped before deriving a policy for an individual partial solution and did not charge the 2048 samples used for difficulty bins to the budget (Section 3.2). The same paper's broader allocation strategy, measured in [[Compute-optimal allocation gains a factor of four over best-of-N]], chooses a strategy per difficulty bin rather than per step of one solution.
- **Control thinking length with a decoding rule.** [[muennighoff2025s1]] introduces budget forcing, trains s1-32B on 1,000 traces, and compares budget-forced sequential scaling against majority voting and REBASE on AIME24 (Sections 3.1, 4.2 and 6.2). It went as far as showing extrapolation from 50% to 57% with a flattening at six times and a context-window failure at 512 steps; its sequential-versus-parallel comparison changes both the model's fine-tuning and the scaling method, and it leaves a general rule for spending budget between thinking longer and sampling more open (Sections 4.2 and 6.2).
- **Prompt the model to critique and revise itself.** [[huang2023correct]] tests intrinsic self-correction without oracle labels on GSM8K, CommonSenseQA and HotpotQA with GPT-3.5-Turbo, GPT-4, GPT-4-Turbo and Llama-2-70b-chat, and tests multi-agent debate against self-consistency at matched response counts on GSM8K (Sections 3 and 4). It went as far as showing that unaided revision lowers accuracy and debate underperforms majority voting at equal responses; it did not test revision procedures with a separate learned mechanism that makes extension pay off, and it does not give a token-budget comparison of extending one answer against restarting.
- **Spend the budget uniformly on independent samples and select.** [[brown2024large]] measures coverage of repeated sampling and the plateau of selection rules on MATH and GSM8K (Sections 2 and 4.1), and [[wu2025inference]] proves the fixed-model limit of majority voting (Section 3.1). These give the breadth baseline and its selection ceiling; they do not condition later attempts on earlier ones, so they leave the depth side and the choice between depth and breadth outside their scope.
