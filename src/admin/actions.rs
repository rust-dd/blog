use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    router::{
        Body, Method,
        content::Form,
        error::{SeeOther, rewrite, see_other},
        route,
    },
};

use super::{
    auth::{self, AdminError},
    store,
    types::{EditorForm, PostInput},
};
use crate::data::db::db;

/// A save or delete that failed, carried back into the editor with what was submitted.
pub struct Rejected {
    pub input: Option<PostInput>,
    pub error: AdminError,
    pub draft_saved: bool,
}

pub fn editor_path(id: Option<&str>) -> String {
    id.map_or_else(|| "/admin/new".to_owned(), |id| format!("/admin/edit/{id}"))
}

/// Saves the submitted fields; publishing and unpublishing save them first too.
#[route(POST "/admin/save")]
async fn save(cx: &Cx, Form(form): Form<EditorForm>) -> Result<SeeOther> {
    let id = form.id();
    let input = form.input();
    let mut saved = None::<String>;
    let result = async {
        auth::require_mutation(cx)?;
        let (id, input) = (id.clone(), input.clone());
        let post = db(cx).run(move |conn| store::save(conn, id, input)).await?;
        saved = Some(post.id.clone());
        let published = match form.intent.as_str() {
            "publish" => true,
            "unpublish" => false,
            _ => return Ok(post),
        };
        db(cx).run(move |conn| store::publish(conn, post.id, published)).await
    }
    .await;

    match result {
        Ok(post) => {
            let intent = if matches!(form.intent.as_str(), "publish" | "unpublish") {
                form.intent.as_str()
            } else {
                "save"
            };
            Ok(see_other(format!("/admin/edit/{}?notice={intent}", post.id)))
        }
        Err(failure) => {
            let draft_saved = saved.is_some();
            let path = editor_path(saved.as_deref().or(id.as_deref()));
            Err(rewrite(path, Body::empty())
                .method(Method::GET)
                .with(Rejected {
                    input: Some(input),
                    error: auth::public(&failure),
                    draft_saved,
                })
                .into())
        }
    }
}

#[derive(Deserialize)]
struct DeleteForm {
    id: String,
}

#[route(POST "/admin/delete")]
async fn delete(cx: &Cx, Form(form): Form<DeleteForm>) -> Result<SeeOther> {
    let result = async {
        auth::require_mutation(cx)?;
        let id = form.id.clone();
        db(cx).run(move |conn| store::delete(conn, id)).await
    }
    .await;
    match result {
        Ok(()) => Ok(see_other("/admin")),
        Err(failure) => Err(rewrite(editor_path(Some(&form.id)), Body::empty())
            .method(Method::GET)
            .with(Rejected {
                input: None,
                error: auth::public(&failure),
                draft_saved: false,
            })
            .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::editor_path;

    #[test]
    fn rejected_forms_return_to_their_editor() {
        assert_eq!(editor_path(None), "/admin/new");
        assert_eq!(editor_path(Some("abc")), "/admin/edit/abc");
    }
}
