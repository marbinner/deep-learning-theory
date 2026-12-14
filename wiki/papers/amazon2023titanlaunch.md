---
type: paper
title: "Amazon Titan Image Generator, Multimodal Embeddings, and Text models are now available in Amazon Bedrock"
authors: [Antje Barth]
year: 2023
venue: "AWS News Blog"
url: "https://web.archive.org/web/20231129202213/https://aws.amazon.com/blogs/aws/amazon-titan-image-generator-multimodal-embeddings-and-text-models-are-now-available-in-amazon-bedrock/"
aliases: ["Titan Text launch post", "Titan launch announcement"]
summary: "The AWS News Blog post of 29 November 2023: Amazon Titan Image Generator and Multimodal Embeddings were introduced that day, and Titan Text Lite and Express became generally available in Amazon Bedrock."
review: draft
---

The launch post is a post of the AWS News Blog, not a paper on arXiv. Its original address is `https://aws.amazon.com/blogs/aws/amazon-titan-image-generator-multimodal-embeddings-and-text-models-are-now-available-in-amazon-bedrock/`; the `url` above is the Wayback Machine capture of 29 November 2023, which serves the post. The tool does not read aws.amazon.com, so `dlt verify` cannot compare its quotes with the post; they were copied from the rendered page and compared with it by hand.

## What it shows

- Announces Amazon Titan Image Generator (preview) and Amazon Titan Multimodal Embeddings as two new Amazon Titan multimodal foundation models, and says that Amazon Titan Text Lite and Amazon Titan Text Express are now generally available in Amazon Bedrock on the date of the post, 29 November 2023, with Amazon Titan Text Embeddings the third available Titan Text foundation model (opening paragraph).
- Says the base models can be used as is or privately customized with the customer's own data through the Amazon Bedrock console (model-access paragraph).
- Says Titan Text Lite has a maximum context length of 4,096 tokens and is a price-performant version ideal for English-language tasks, highly customizable and fine-tunable for tasks such as article summarization and copywriting; Titan Text Express has a maximum context length of 8,192 tokens and is ideal for open-ended text generation, conversational chat and retrieval augmented generation work flows (Titan Text section).
- Lists the available regions at launch: the Titan Text foundation models in US East (N. Virginia), US West (Oregon), Asia Pacific (Singapore, Tokyo) and Europe (Frankfurt) (Availability and pricing).

## Limits

- The post is a launch announcement, not a technical report: it names no training data, no post-training method, no parameter counts and no licence.
- It gives the context lengths of the text models as 4,096 and 8,192 tokens; the AI Service Card of the same models (paper note `aws2023titan`) gives 4,000 and 8,000, and the [[Amazon Titan Text Lite]] and [[Amazon Titan Text Express]] entries record the card's numbers, the sources they cite.