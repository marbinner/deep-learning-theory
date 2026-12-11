---
type: concept
summary: "How performance scales with the compute spent at inference, by sampling, search or longer reasoning."
home: "[[Scale and emergence]]"
prerequisites: ["[[Neural scaling laws]]", "[[Transformers]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> The accuracy of a language model on a problem often rises when it is allowed to spend more compute on that one problem — drawing more samples, searching against a verifier, or revising an answer — and both the shape of the rise and the point at which it stops can be measured, and in one case proved.

**Test-time compute scaling** is the study of how the accuracy of a trained model changes with the computation it spends when it answers, rather than with the computation spent to train it. The compute can go into more samples of the same model, into a search that scores steps and keeps the promising ones, or into revising an answer in sequence; on a mathematics or coding problem it is measured in generated tokens, and so in FLOPs that grow with the number of samples and with the model's size ([[brown2024large]], Section 2.3). The question matters for deployment, because a smaller model with a large inference budget can need fewer FLOPs than a larger model with a small one at the same accuracy ([[wu2025inference]], Section 4.2), and because the answer decides how much of a fixed budget belongs to pretraining and how much to inference ([[snell2024scaling]], Section 7).

## Intuition

There are two places to spend compute, and they do different things. Drawing more samples changes the collection of answers that are available, without changing the model; a search or a sequence of revisions can also change which answers are proposed next, by conditioning on earlier attempts or on a verifier's scores ([[snell2024scaling]], Section 2). Choosing among the answers is the other place: a reward model, a majority vote, a proof checker or unit tests decide which sample is returned, and one more sample is worthless if nothing can tell that it is the correct one ([[brown2024large]], Section 1).

For independent samples the gains are concave in the budget. Each further sample is drawn independently of the ones before it, so it can only add the problems that none of the earlier samples solved, and those become rarer as the budget grows; the definition of [[coverage of repeated sampling]] makes this exact. The paper reports that the relation between coverage and the number of samples is often close to log-linear over the four orders of magnitude from one sample to ten thousand ([[brown2024large]], Section 3.1). A model that rarely produces a correct answer can still gain a great deal from a large budget: the paper reports that the smallest models show some of the sharpest increases in coverage, with Gemma-2B on CodeContests rising from 0.02% to 7.1% between one and 10,000 samples ([[brown2024large]], Section 2.2).

The second half of the picture is selection. Coverage assumes a check that always knows a correct sample, which unit tests and proof checkers approximate on coding and formal-proof tasks; the paper reports that these checks also fail in both directions ([[brown2024large]], Section 4.2). On word problems there is no such check, and the rules that are used instead — majority voting and reward models — stop improving long before coverage does ([[brown2024large]], Section 4.1). The gap between coverage and the success rate of a selection rule is therefore a distinct quantity from coverage itself, and it grows with the budget.

## The smallest model that shows it

Take one problem and a model that produces a correct answer with probability $q$ on each independent sample. With a check that recognises a correct answer, the probability that the problem is solved by any of $k$ samples is $1 - (1 - q)^k$: increasing in $k$, concave, and equal to one only in the limit. Nothing about a network enters this expression; it is the arithmetic of independent draws, and it is what the definition of coverage gives when the samples are independent and the model's probability of success is the same on every draw.

That model has two features. First, the curve flattens: going from 1 to 100 samples raises the coverage of a model with $q = 0.01$ from 1% to 63%, and the next 900 samples add the remaining 37 points only as the draws become almost certain to include the right answer. Second, the curve depends on the model only through the budget: a lower $q$ moves the whole curve to larger budgets, and the paper reports that the coverage curves of different models of one family have about the same slope and differ by a horizontal offset ([[brown2024large]], Section 3.2).

On five pass-fail problem sets, coverage rises with the number of samples, up to 10,000 samples on GSM8K, MATH, MiniF2F-MATH and CodeContests and up to 250 on SWE-bench Lite, and the paper fits the measured curves with an exponentiated power law, with MiniF2F-MATH as the clearest exception; on MATH and CodeContests the range of model sizes runs from 70 million to 70 billion parameters:

![[Coverage grows nearly log-linearly with the number of samples]]

The fit is a description of the curves, not a consequence of the model above: the paper reports that the laws are not as exact as those of training, and that some curves, such as Llama-3-8B-Instruct on MiniF2F-MATH, do not follow the fitted form closely ([[brown2024large]], Section 3.1). The paper also reports that within one model family the curves of different model sizes have about the same slope and differ by a horizontal offset, so that the multiplicative increase in the budget needed to raise coverage by a fixed amount is roughly constant across sizes ([[brown2024large]], Section 3.2).

## Formal statement

The sharpest statement the wiki holds about a budget of samples concerns majority voting, the selection rule that needs no verifier. It says that the accuracy of majority voting has a limit, that the limit is the accuracy of the model's most probable answer, and that the approach is exponentially fast:

![[Majority voting converges to the model's most probable answer]]

Two consequences are worth separating. The theorem is about a fixed model on a fixed set of problems, and its limit is a property of that pair: the theorem does not say how large the limit is, and a model whose most probable answer is wrong on a problem contributes nothing on that problem in the limit. Second, the theorem is a statement about voting, not about sampling in general; a search that changes the distribution of the proposals is outside it, and the paper that proves it leaves the analysis of its own tree search to future work ([[wu2025inference]], Section 4.3).

The theorem fixes the limit of one selection rule; the fits describe coverage, a different quantity. Coverage rises towards the fraction of problems that the model can solve at all as samples accumulate, while the theorem describes the success rate of majority voting, which rises towards the accuracy of the model's most probable answer.

## Evidence and limits

The choice among ways of spending a budget matters as much as the size of the budget. On the 500 test problems of MATH, allocating the budget per problem by its difficulty — more revisions on the easy problems and a balance of revisions and parallel samples on the hard ones — nearly matches a fixed best-of-N baseline with up to four times less compute ([[snell2024scaling]], Sections 5.3 and 6.2):

![[Compute-optimal allocation gains a factor of four over best-of-N]]

The same paper compares the two places to spend compute directly, by matching the total FLOPs of a model about 14 times larger. Which side wins depends on the difficulty of the problems and on how many tokens the deployment generates per pretraining token:

![[Test-time compute beats a much larger model on easy problems]]

The limits are of three kinds. There is a limit from selection: majority voting and reward models plateau at about a hundred samples while coverage passes 95%, so on the tasks without an automatic check the coverage curves are not the success rates that a system attains ([[brown2024large]], Section 4.1):

![[Selection methods plateau while coverage keeps rising]]

There is a limit from the hardest problems: the paper that measures it by difficulty reports that spending more test-time compute brings very little on the most difficult problems ([[snell2024scaling]], Section 8), on which no method it tried makes much meaningful progress ([[snell2024scaling]], Section 5.3). And there is a limit from the accounting: the compute spent on estimating a problem's difficulty is not counted in the budgets that the allocation result reports ([[snell2024scaling]], Section 3.2), and the FLOPs comparison holds the pretraining data of the larger model fixed ([[snell2024scaling]], Section 7).

## Relation to other ideas

The subject is the inference-time counterpart of [[neural scaling laws]]. Those relate the test loss to parameters, data and training compute, and the fits are power laws over many orders of magnitude; here the quantity is the accuracy on a set of problems, the budget is spent after training, and the fits are concave curves with a limit. The two are compared directly when a fixed number of FLOPs is split between pretraining a larger model and answering with a smaller one ([[snell2024scaling]], Section 7), and the same paper notes that pretraining compute can be traded for training data as well, which it does not vary ([[snell2024scaling]], Section 7).

Spending compute on longer outputs is a third form of the same question. Emitting intermediate tokens enlarges the class of problems a fixed-depth transformer can solve ([[Chain-of-thought expressivity]]), and the papers here treat a longer reasoning path as part of a sample rather than as a separate budget line: the samples of [[brown2024large]] are whole chains of thought, and the revisions of [[snell2024scaling]] are sequences of such chains. How the length of a sample and the number of samples should be traded at a fixed token budget is not settled by any result the wiki holds.

What is missing is a law that covers the selection rule as well as the samples. The theorem fixes the limit for majority voting, the measurements show where selection rules plateau, and the allocation results show that the budget can be spent better than a fixed strategy spends it; no result the wiki holds predicts the accuracy of a given allocation on a given problem without measuring it, beyond the limit that the theorem fixes for majority voting. The wiki has no original result on this subject.
