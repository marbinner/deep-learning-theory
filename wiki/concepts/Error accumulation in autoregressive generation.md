---
type: concept
summary: In an autoregressive model each token is generated from the model's own previous outputs, so a per-token error becomes a much larger error of whole generations.
home: "[[Scale and emergence]]"
prerequisites: ["[[Next-token prediction]]"]
status: partial
review: draft
---

> [!claim]
> An autoregressive model feeds each token it generates back as the input of the next, so a small per-token error rate does not keep the error of a whole generation small: with the per-token error fixed, the probability that a long response is exactly right falls geometrically with its length, and a predictor trained on the target's own prefixes can cost a term quadratic in the horizon.

**Error accumulation** is the growth of the error of a generated sequence beyond the error of its individual tokens. It arises because the two phases of a sequence model use different inputs: at training the model reads the true tokens before the one it predicts, and at inference it reads the tokens it has itself produced ([[bengio2015scheduled]], Section 1; [[bachmann2024pitfalls]], Section 2). A mistake at one position is therefore fed back as the input of the next, and the model meets a prefix that it did not meet while it was trained. The page states the two quantitative forms of the effect, the setting in which each is proved or derived, and the experiment that compares two training procedures on the same architecture; it is a companion to [[Next-token prediction]], which is about what the objective asks the model to learn, and to [[Length generalization]], which is about the length of the input rather than the length of the output.

The effect matters because a language model is used on generations much longer than one token. A per-token accuracy that looks high is compatible with a long generation that contains a mistake, and the mistake then conditions every later token; the statements below say how the two numbers are related. One is for a sequential predictor that is trained on the states of an expert, one is for a next-token model whose per-token error is fixed, and one experiment compares two training procedures on the same architecture.

## Intuition

A sequence model defines a distribution over responses by the chain rule: the probability of a response is the product of the probability it gives to each token after the tokens before it. At inference, the tokens before it are its own, so the distribution it samples from is not the one on which its per-token accuracy was measured ([[bengio2015scheduled]], Section 1). The per-token error on the true prefixes can be small while the model has no idea what to do after a token it would not have chosen, and that is the state in which the rest of the response is generated ([[bengio2015scheduled]], Section 2.3).

Two numbers are easy to conflate, and the difference between them is the whole subject. A per-token error rate is a fraction, and the expected number of wrong tokens in a response of $T$ tokens is $T$ times it, which grows linearly in $T$; the probability that no token is wrong is a product of the per-token probabilities, which falls geometrically ([[The probability of an exactly correct generation falls exponentially with its length]]). A model that is right on 99 per cent of tokens has a per-token error of 0.01; the expected number of wrong tokens in 200 positions is two, while the probability that none of the 200 positions is wrong is about one in eight. The first number is why the model looks good on a benchmark that scores tokens; the second is why a long generation is often wrong as a whole.

The mechanism is the feedback, not the model. The same argument applies to a recurrent network that reads its own previous output ([[bengio2015scheduled]], Section 1), to a policy that acts on the states its own actions produce ([[ross2011reduction]], Section 1), and to a next-token predictor that samples from its own conditionals ([[bachmann2024pitfalls]], Section 3). What changes between them is the quantity that is bounded and the assumption under which the per-token error is measured.

## The smallest model that shows it

The smallest model is a response of two tokens with a per-token error rate $\varepsilon$ on the correct prefix. The probability that both tokens are right is the product of the two per-token probabilities, so it is about $(1-\varepsilon)^2$: the error of the response is about $2\varepsilon$, twice the per-token rate, and the factor is the number of tokens. Extending the response to $T$ tokens raises the per-token probability to the power $T$, which is the statement of [[The probability of an exactly correct generation falls exponentially with its length]]. Nothing about a network enters this calculation; it is the chain rule applied to a model that reads its own output ([[bachmann2024pitfalls]], Section 3).

The smallest model in which the error is measured against a target rather than assumed is the one of [[ross2011reduction]]: a predictor that chooses an action at each of $T$ steps, trained by supervised learning on the states that an expert visits, with a zero-one loss against the expert. The per-step loss on the expert's states is $\varepsilon$, and the cost of the predictor over the horizon is at most the expert's plus $T^2\varepsilon$ ([[ross2011reduction]], Theorem 2.1). The quadratic factor is the price of the feedback: a mistake at one step can put the predictor in a state unlike those of the expert, and the number of later steps is of order $T$ ([[ross2011reduction]], Section 1). The source notes that the bound is tight, with a sequence-prediction example in which the extra cost grows quadratically (Section 2.1).

The two models show the same mechanism at different levels. The first fixes the per-token error and asks for the probability of an exact response ([[The probability of an exactly correct generation falls exponentially with its length]]); the second fixes the training distribution and asks for the cost of the predictor's own ([[A sequentially trained predictor costs at most quadratically in the horizon]]). The first is a calculation, the second a theorem about a learned predictor, and the page keeps them apart for that reason.

## Formal statement

The property itself is a definition, not a result.

![[Compounding of errors]]

The first quantitative form is the theorem of [[ross2011reduction]] for a predictor trained on an expert's states. It is stated for a sequential decision problem rather than for a language model, and the paper says that structured prediction is the case in which the dynamics simply pass earlier predictions on as inputs (Section 5.3), which is the form that an autoregressive generator takes.

![[A sequentially trained predictor costs at most quadratically in the horizon]]

The theorem is about the expected cost of the predictor under the distribution of states it induces, and it is tight: the source gives a sequence-prediction example in which the extra cost is quadratic in the horizon ([[ross2011reduction]], Section 2.1). It does not say that a trained network attains the bound, and it does not give the constant.

The second form is the calculation for a next-token model whose per-token error is fixed. It is a consequence of the chain rule and holds for any model, data and architecture, which is why it names no setting.

![[The probability of an exactly correct generation falls exponentially with its length]]

The calculation is the reason a per-token accuracy is a poor guide to the quality of a long generation, and the theorem is the reason a predictor trained on the target's own inputs can be much worse than its per-token loss suggests ([[The probability of an exactly correct generation falls exponentially with its length]]; [[A sequentially trained predictor costs at most quadratically in the horizon]]). Neither says that the other follows: the calculation assumes a per-token error on the correct prefix, and the theorem bounds a cost rather than a probability of an exact response.

## Evidence and limits

The experiment on the page compares the two training procedures on the same architecture and data. It is evidence that the mismatch costs accuracy in practice, and it is an observation on three tasks; only the speech experiment reports a per-token error on the ground-truth prefixes, the next-step frame error rate of Table 3, and the captioning and parsing experiments report none.

![[Scheduled sampling improves image captioning over teacher forcing]]

The experiment shows that training on a mixture of the true token and the model's own improves generation, which the paper reads as a model more resilient to failures from the mismatch ([[bengio2015scheduled]], Section 4.1). The captioning experiment does not measure a per-token error rate, and on parsing the paper says it cannot separate the effect of the mismatch from overfitting ([[bengio2015scheduled]], Section 4.2). The three tasks are image captioning, constituency parsing and speech recognition, with an LSTM in each, and the page's statements say nothing about whether the finding holds for a transformer or for a longer generation.

What the statements do not show is as important as what they do. The calculation of the second form assumes that the per-token error is small on the correct prefixes, and [[bachmann2024pitfalls]] argues that this assumption is not guaranteed: teacher-forced training can fail to learn an accurate next-token predictor at all, so that the error is there from the first token and does not compound from a small rate (Section 4). In that failure the model is already wrong on the distribution it was trained on, and the paper's path-finding experiment is the demonstration. The two failures are different, and the paper says so explicitly: the snowballing failure is a failure of inference, and the teacher-forcing failure is a failure of learning ([[bachmann2024pitfalls]], Section 3 and Appendix B).

The theorem's setting is a sequential decision problem with a bounded cost and an expert whose states are the training distribution. It does not say how a network trained by gradient descent on text relates to that setting, and the source's experiments are on a racing game, a platform game and a handwriting benchmark with linear controllers and linear SVMs ([[ross2011reduction]], Section 5), not on a language model. The bridge from the theorem to a language model is the paper's remark that structured prediction is the degenerate case, and it is a remark about the form of the problem, not a measurement.

No statement on this page gives a per-token error rate for a trained language model, nor the length at which its generation fails. The experiment measures a difference between two training procedures, and the two formal statements are about a per-token rate that is assumed or measured on the target's prefixes. A reader who wants the rate of a particular language model has to measure it, and the page does not supply it.

## Relation to other ideas

**The training-inference mismatch** is the cause that the page's experiment attacks. [[Scheduled sampling]] is the procedure that trains on a mixture of the true and the generated token, and the experiment shows that it helps on the tasks it was tried on ([[bengio2015scheduled]], Section 4). The same idea appears in [[ross2011reduction]] as DAgger, which collects the states that the learned policy visits and trains on them (Section 3); the page's theorem is about the supervised approach, which does not.

**Next-token prediction** is the objective whose two phases the page separates. [[Next-token prediction]] states what the objective asks for and the failure of teacher forcing that [[bachmann2024pitfalls]] identifies; that failure is not the compounding of this page, and the paper says the two failure modes are distinct and demand different solutions (Appendix B). The paper's distinction is between a model that has learned a good predictor and executes it badly, which is this page, and a model that has not learned one, which is the other ([[bachmann2024pitfalls]], Section 3 and Appendix B).

**Chain of thought** lengthens the response, and the calculation of this page says what happens to the probability of an exact match as the length grows with the per-token error held fixed ([[The probability of an exactly correct generation falls exponentially with its length]]). It says nothing about whether the extra tokens make each step easier, which is the question that [[Chain of thought beats direct prediction on serial tasks in experiments]] and [[Chain-of-thought expressivity]] address.

**Length generalization** is the neighbouring property, and it is different: there the input is longer than those in training and the output can be short, while here the output is long and the input can be one the model has seen. The statements of the two pages are about different quantities: one is the accuracy of a model on longer inputs, the other the error over a longer output.

**Backtracking** is an inference-time remedy that [[bachmann2024pitfalls]] mentions: a wrapper that verifies a token and backtracks can in principle elicit a plan that the model has learned, which the paper says is a way to separate the failure of execution from the failure of learning (Section 3). [[bengio2015scheduled]] names beam search as a way to mitigate the training-inference discrepancy, while noting that it keeps only a small number of sequences for a recurrent model (Section 1). The page's calculation is about sampling from the model's own conditionals, and a search that considers several responses is a different procedure whose error the statements here do not bound.
