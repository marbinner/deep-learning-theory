---
type: paper
title: "Editing Models with Task Arithmetic"
authors: [Gabriel Ilharco, Marco Tulio Ribeiro, Mitchell Wortsman, Suchin Gururangan, Ludwig Schmidt, Hannaneh Hajishirzi, Ali Farhadi]
year: 2023
venue: "International Conference on Learning Representations (ICLR 2023)"
arxiv: "2212.04089"
review: draft
summary: Introduces task vectors, the difference between fine-tuned and pre-trained weights, and shows that negating, adding and combining them steers a model's behavior on image and text tasks.
---

## What it shows

> [!notation]
> - $\tau$ — a task vector: the element-wise difference between the fine-tuned weights and the pre-trained weights.

- Introduces the **task vector** $\tau = \theta_{\mathrm{ft}} - \theta_{\mathrm{pre}}$, the element-wise difference between the weights of a model fine-tuned on a task and the weights of the same model before fine-tuning, where a task is a dataset and a loss function (Section 2). A task vector is applied to any model of the same architecture by element-wise addition with a scaling term, $\theta_{\mathrm{new}} = \theta + \lambda \tau$, with $\lambda$ chosen on a held-out validation set; with $\lambda = 1$ the result is the fine-tuned model itself (Section 2).
- Reports that **negating** a task vector degrades performance on its task with little change on control tasks: on CLIP image classifiers, negation lowers the average accuracy on eight target tasks by 45.8 percentage points on ViT-L/14 with little loss of ImageNet accuracy (Table 1); on GPT-2 Large it lowers toxic generations from 4.8% to 0.8% with perplexity on WikiText-103 within 0.5 points of the pre-trained model (Table 2). Negation decreases the target accuracy with little change on the control task, while a random vector hardly changes the target accuracy and gradient ascent degrades the control task (Sections 3.1–3.2).
- Reports that **adding** task vectors builds multi-task models: pairs of vectors reach 98.9% of the accuracy of two specialized fine-tuned models on average, and adding all eight vectors of the CLIP tasks reaches 91.2% average normalized accuracy in one model (Section 4.1); on T5 models, adding external task vectors found on the Hugging Face Hub improves fine-tuned accuracy on four GLUE tasks by up to 0.8 points (Table 3).
- Reports that task **analogies** of the form "A is to B as C is to D" transfer: combining the task vector of C with the difference of the task vectors of B and A improves accuracy on the fourth task without labeled data from it, on sentiment analysis across domains (Table 4) and on subpopulations of photos and sketches (Section 5).
- Reports that task vectors for different tasks are typically close to orthogonal, with the largest cosine similarities between semantically similar tasks (Figure 5), and that intermediate task vectors produced during fine-tuning converge rapidly to the direction of the final one (Figure 7).

## Limits

Task vectors depend on element-wise operations on weights, so they apply only to models of the same architecture, and all the experiments take every vector from the same pre-trained initialization (Section 6). The scaling term $\lambda$ is chosen on held-out validation sets (Section 2). The paper reports no theory: the closeness of task vectors is observed and the explanation for why addition interferes little is a speculation ("we speculate", Section 6). The experiments are image classification with CLIP models, text generation with GPT-2, text classification with T5, and the analogy experiments; no result is proved.
