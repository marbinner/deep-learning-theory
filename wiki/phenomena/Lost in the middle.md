---
type: phenomenon
aliases: [Lost-in-the-middle, Lost in the middle effect]
summary: Language models use information at the start and the end of a long input context better than information in the middle.
home: "[[Phenomena]]"
prerequisites: ["[[In-context learning]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> A language model answers a question from a long input context more accurately when the passage that answers it stands at the start or the end of the context than when it stands in the middle, and a model with a longer context window is not necessarily better at using it.

**Lost in the middle** is the observation that a language model's accuracy on a task that needs one piece of information from a long input depends on where in the input that piece stands: accuracy is highest when it is at the very beginning or the very end, and falls when it is in the middle, so that accuracy as a function of position is U-shaped. [[liu2024lost]] named the effect and measured it on multi-document question answering and on a synthetic key-value retrieval task, in open and closed models. It is a limit on what a model takes from its input context, and so on [[in-context learning]]: the same information in the same prompt is used differently depending on where it stands. It matters because retrieval-augmented generation puts the retrieved passages in the prompt, and the effect says that a passage is used less when it is retrieved into the middle of the prompt than when it is placed at an edge, however relevant it is. The effect is easy to measure and, so far, explained only in part.

## The phenomenon

The measurement holds everything fixed except the position of the passage that answers the question. In the multi-document task the model is given a question and $k$ documents, one of which contains the answer, and the documents are reordered so that the answering document stands at each position in turn; the question, the documents and the instruction do not change.

![[Accuracy on multi-document question answering is higher with the answer at the start or the end of the context]]

The curve is not a small effect of ordering. For GPT-3.5-Turbo the accuracy falls by more than 20 percentage points from the best position to the worst, and with 20 or 30 documents the worst position is below the accuracy the model reaches with no documents at all, so the model does worse with the relevant document in front of it than without it. [[liu2024lost]] call the advantage of the beginning the primacy bias and that of the end the recency bias, and the models differ in which end they favour: the smallest Llama-2 models are recency-biased only, while the 13B and 70B models show both ends.

The same curve appears when the task is stripped of language. In the key-value retrieval task the context is a list of random identifiers, each paired with a random value, and the model must return the value paired with a given key: the answer is a string that stands next to the key and needs no reasoning about its meaning.

![[Key-value retrieval degrades when the pair to retrieve is in the middle of the context]]

[[liu2024lost]] design the task to remove natural-language semantics, so that it tests the ability to retrieve a matching token and little else; the dip survives there, and it is not universal, since Claude-1.3 answers the task almost perfectly at every length and position.

## The smallest model that shows it

[[hsieh2024found]] model the attention, not the accuracy curve. Their model has two terms: the relevance of a document to the query, and a term that depends only on the document's position.

![[Positional attention bias]]

That model is not a theory of where the position term comes from. It is a description fitted to one model, and it is useful because it can be estimated and then removed: the attention on a document minus the attention on a fixed dummy document at the same position is an estimate of the relevance, up to the constant relevance of the dummy, free of the position term. The estimate is what the intervention of the next section uses.

![[Attention weights are U-shaped in the position of a document]]

## Explanations

The explanation that [[hsieh2024found]] propose is that the position term is the cause: the attention that the documents at the two ends receive, whatever their content, dominates the attention that a relevant document in the middle receives, so the relevant document is not used in the answer.

![[Positional attention bias produces the lost-in-the-middle effect]]

The evidence that [[hsieh2024found]] give is that the attention is U-shaped in position, that the documents in the half receiving more attention are the ones most likely to appear in the response, and that removing the estimated position term changes the answers. The last of these is an intervention on the model's attention at inference time.

![[Calibrating attention against a dummy document improves multi-document question answering]]

A second explanation puts the cause in training rather than in inference. [[an2024make]] hypothesize that the general training data teach the model that important information stands at the beginning and the end: in autoregressive pretraining the next token depends more on nearby tokens, and in instruction fine-tuning the system message stands at the beginning. On that hypothesis the bias is learned, and training on data whose answers stand at random positions should remove it.

![[Information-intensive training largely removes the middle dip in a 7B model]]

Each paper supports its explanation with an intervention: [[hsieh2024found]] change the attention at inference, and [[an2024make]] change the training data.

A change to the model that does not remove the curve is instruction fine-tuning. The base model and its instruction-tuned version both show it, so the curve does not need the instruction-tuning stage to appear.

![[Instruction fine-tuning does not remove the middle dip]]

The authors of the multi-document experiment, [[liu2024lost]], offer a third, narrower hypothesis for the one architectural comparison they make: the bidirectional encoder of an encoder-decoder model processes each document together with the documents after it, which may let it weigh the documents against each other. They do not test it.

## How robust is it?

The effect depends on the model, on the task and on the length of the context.

- **Architecture.** Encoder-decoder models are nearly flat in position while the input is within the sequence length their encoder was trained on, and show the dip only beyond it.

![[Encoder-decoder models vary little with the position of the answer within their training sequence length]]

- **Training.** A 7B model fine-tuned on question answering whose answers stand at random positions has a nearly flat curve on the retrieval tasks of [[an2024make]], while its backbone has a large dip. The backbone and the trained model share an architecture, and the fine-tuning is what differs between them.
- **Prompt.** Placing the query before and after the data makes key-value retrieval near perfect for every model, and leaves the curve of multi-document question answering almost unchanged.

![[Query-aware contextualization removes the position effect on key-value retrieval but not on multi-document question answering]]

- **Task.** The dip appears in both tasks here, and it is absent from Claude-1.3 on key-value retrieval.
- **Context length.** The encoder-decoder comparison shows that the curve depends on whether the input is longer than what the model was trained on, not only on the model's stated context window.

[[liu2024lost]] also report that an extended-context version of a model is no better at using its context than the shorter-context version wherever both fit, so a larger context window is not by itself a remedy.

## Relation to other ideas

[[liu2024lost]] note that the curve resembles the serial-position effect of psychology, in which people remember the first and the last items of a list best, and that a self-attention layer is in principle able to retrieve any token from its context, so a position effect in a transformer is not forced by the architecture. The effect also bears on [[in-context learning]], where the examples of a task stand in the input: the papers here study the retrieval of one passage from the context and do not report how the position of the examples changes what a model learns from them.

## What is not understood

- **Where the position term comes from.** [[hsieh2024found]] measure it and remove it but do not derive it from the architecture or the training. [[an2024make]] hypothesize a bias in the training data and show that training can remove the effect, but do not test the hypothesis against other explanations.
- **Whether the effect is about retrieval only.** The measurements are on tasks that need one passage or one value. The papers do not report how the curve behaves on tasks that need several pieces of information from different positions, or on reasoning over a long context.
- **What calibration costs elsewhere.** [[hsieh2024found]] note that the positional bias may help on tasks whose structure puts the important information at the edges, and that their calibration needs extra forward passes that grow with the number of documents. They report no task on which removing the bias makes a model worse.
- **Which intervention is enough.** The prompt change that removes the effect on key-value retrieval does not remove it on multi-document question answering, and [[liu2024lost]] leave other decoding methods to future work.
