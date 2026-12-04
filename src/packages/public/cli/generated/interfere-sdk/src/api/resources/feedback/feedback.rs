use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct FeedbackClient {
    pub http_client: HttpClient,
}

impl FeedbackClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Records feedback on a problem in the workspace.
    ///
    /// # Arguments
    ///
    /// * `workspace` - Workspace URL slug, using lowercase letters, numbers, and hyphens.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use interfere_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = InterfereClient::new(config).expect("Failed to build client");
    ///     client
    ///         .feedback
    ///         .submit_problem_feedback(
    ///             &"workspaceSlug".to_string(),
    ///             &"problemId".to_string(),
    ///             &SubmitProblemFeedbackRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_problem_feedback(
        &self,
        workspace: &str,
        problem_id: &str,
        request: &SubmitProblemFeedbackRequest,
        options: Option<RequestOptions>,
    ) -> Result<SubmitProblemFeedbackResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(&options, &[&["clerkSession"] as &[&str]])
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v3/workspaces/{}/problems/{}/feedback",
                    workspace, problem_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Records a thumbs up or down on a question Interfere's investigator asked about a problem, with optional categories and an optional comment. Get question ids from problemQuestions. Rate only on the user's behalf: show them the rating first and send it once they agree.
    ///
    /// # Arguments
    ///
    /// * `workspace` - Workspace URL slug, using lowercase letters, numbers, and hyphens.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use interfere_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = InterfereClient::new(config).expect("Failed to build client");
    ///     client
    ///         .feedback
    ///         .submit_ask_rating(
    ///             &"workspaceSlug".to_string(),
    ///             &"problemId".to_string(),
    ///             &SubmitAskRatingRequest {
    ///                 ask_id: "askId".to_string(),
    ///                 rating: SubmitAskRatingRequestRating::Up,
    ///                 reasons: None,
    ///                 comment: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_ask_rating(
        &self,
        workspace: &str,
        problem_id: &str,
        request: &SubmitAskRatingRequest,
        options: Option<RequestOptions>,
    ) -> Result<SubmitAskRatingResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(&options, &[&["clerkSession"] as &[&str]])
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v3/workspaces/{}/problems/{}/ask-ratings",
                    workspace, problem_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Removes the caller's thumbs up or down, with its categories and comment, from a question Interfere's investigator asked. Undo only on the user's behalf.
    ///
    /// # Arguments
    ///
    /// * `workspace` - Workspace URL slug, using lowercase letters, numbers, and hyphens.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use interfere_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = InterfereClient::new(config).expect("Failed to build client");
    ///     client
    ///         .feedback
    ///         .clear_ask_rating(
    ///             &"workspaceSlug".to_string(),
    ///             &"problemId".to_string(),
    ///             &"askId".to_string(),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn clear_ask_rating(
        &self,
        workspace: &str,
        problem_id: &str,
        ask_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SubmitAskRatingResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(&options, &[&["clerkSession"] as &[&str]])
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "v3/workspaces/{}/problems/{}/ask-ratings/{}",
                    workspace, problem_id, ask_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Submits workspace feedback to the Interfere team: a feature request, a bug in Interfere, or a problem that Interfere failed to detect (kind `missed`). Reuse the original request identity when retrying the same submission.
    ///
    /// # Arguments
    ///
    /// * `workspace` - Workspace URL slug, using lowercase letters, numbers, and hyphens.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use interfere_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = InterfereClient::new(config).expect("Failed to build client");
    ///     client
    ///         .feedback
    ///         .submit_workspace_feedback(
    ///             &"workspaceSlug".to_string(),
    ///             &SubmitWorkspaceFeedbackRequest {
    ///                 issue_id: "issueId".to_string(),
    ///                 kind: SubmitWorkspaceFeedbackRequestKind::Feature,
    ///                 message: "message".to_string(),
    ///                 need_id: "needId".to_string(),
    ///                 title: None,
    ///                 attachments: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_workspace_feedback(
        &self,
        workspace: &str,
        request: &SubmitWorkspaceFeedbackRequest,
        options: Option<RequestOptions>,
    ) -> Result<SubmitWorkspaceFeedbackResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(&options, &[&["clerkSession"] as &[&str]])
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            o.max_retries = Some(0);
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v3/workspaces/{}/feedback", workspace),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
