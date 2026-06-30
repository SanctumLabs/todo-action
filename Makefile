.PHONY: act
act: ## Run Github actions locally to test
  	act -W .github/workflows/dev.yaml

.PHONY: action.publish.github
action.publish.github: ## Publish action to Github Registry
	act -a "${GITHUB_USERNAME}" -s "GITHUB_TOKEN=${GITHUB_TOKEN}"  -W .github/workflows/docker.yaml