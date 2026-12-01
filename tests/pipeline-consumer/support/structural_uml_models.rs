//! Reference frontend that constructs models directly from fixed fixture expectations.

use diagrs::{
    structural::uml::{class, deployment, object, use_case},
    Application, Block, Diagnostic, Frontend, Origin, SourceFile,
};

pub const CLASS: &str = include_str!("../fixtures/m7m/class.diagram");
pub const OBJECT: &str = include_str!("../fixtures/m7m/object.diagram");
pub const USE_CASE: &str = include_str!("../fixtures/m7m/use-case.diagram");
pub const DEPLOYMENT: &str = include_str!("../fixtures/m7m/deployment.diagram");
pub const NOTATION: &str = "reference-models";

fn origin(source: &SourceFile, command: &str) -> Origin {
    let start = source.text().find(command).unwrap();
    Origin::direct(source.span(start..start + command.len()).unwrap())
}

fn class_model(source: &SourceFile) -> class::Model {
    use class::{ClassifierKind::*, MemberKind::*, RelationKind::*};
    let mut model = class::Model::default();
    let account = model.add_classifier(
        Class,
        "Account".into(),
        Some("ACCOUNT".into()),
        origin(source, "class ACCOUNT \"Account\""),
    );
    let savings = model.add_classifier(
        Class,
        "Savings account".into(),
        Some("SAVINGS".into()),
        origin(source, "class SAVINGS \"Savings account\""),
    );
    let audit = model.add_classifier(
        Interface,
        "Auditable".into(),
        Some("AUDIT".into()),
        origin(source, "interface AUDIT \"Auditable\""),
    );
    model
        .add_member(
            account,
            Attribute,
            "currency".into(),
            Some("Currency".into()),
            origin(source, "attribute ACCOUNT currency: Currency"),
        )
        .unwrap();
    model
        .add_member(
            audit,
            Operation,
            "audit".into(),
            None,
            origin(source, "operation AUDIT audit()"),
        )
        .unwrap();
    model
        .add_relation(
            Inheritance,
            savings,
            account,
            None,
            origin(source, "SAVINGS specializes ACCOUNT"),
        )
        .unwrap();
    model
        .add_relation(
            Realization,
            account,
            audit,
            None,
            origin(source, "ACCOUNT implements AUDIT"),
        )
        .unwrap();
    model
        .add_relation(
            Association,
            account,
            audit,
            Some("records".into()),
            origin(source, "ACCOUNT associates AUDIT \"records\""),
        )
        .unwrap();
    model
}

fn object_model(source: &SourceFile) -> object::Model {
    let mut model = object::Model::default();
    let cart = model.add_object(
        "Café cart".into(),
        Some("CART".into()),
        origin(source, "object CART \"Café cart\""),
    );
    let order = model.add_object(
        "Order #1".into(),
        Some("ORDER".into()),
        origin(source, "object ORDER \"Order #1\""),
    );
    assert!(model.add_field(
        cart,
        "total".into(),
        "19.50".into(),
        origin(source, "field CART total = 19.50")
    ));
    assert!(model.add_field(
        cart,
        "coupon".into(),
        "".into(),
        origin(source, "field CART coupon =")
    ));
    model
        .add_relation(
            object::RelationKind::Link,
            cart,
            order,
            Some("checks out".into()),
            origin(source, "CART links ORDER \"checks out\""),
        )
        .unwrap();
    model
}

fn use_case_model(source: &SourceFile) -> use_case::Model {
    use use_case::{ElementKind::*, RelationKind::*};
    let mut model = use_case::Model::default();
    let customer = model
        .add_element(
            Actor,
            "Customer".into(),
            Some("CUSTOMER".into()),
            None,
            origin(source, "actor CUSTOMER \"Customer\""),
        )
        .unwrap();
    let checkout = model
        .add_element(
            Boundary,
            "Checkout system".into(),
            Some("CHECKOUT".into()),
            None,
            origin(source, "boundary CHECKOUT \"Checkout system\""),
        )
        .unwrap();
    let pay = model
        .add_element(
            UseCase,
            "Pay".into(),
            Some("PAY".into()),
            Some(checkout),
            origin(source, "use case PAY \"Pay\" within CHECKOUT"),
        )
        .unwrap();
    let verify = model
        .add_element(
            UseCase,
            "Verify card".into(),
            Some("VERIFY".into()),
            Some(checkout),
            origin(source, "use case VERIFY \"Verify card\" within CHECKOUT"),
        )
        .unwrap();
    let receipt = model
        .add_element(
            UseCase,
            "Send receipt".into(),
            Some("RECEIPT".into()),
            Some(checkout),
            origin(source, "use case RECEIPT \"Send receipt\" within CHECKOUT"),
        )
        .unwrap();
    model
        .add_relation(
            Association,
            customer,
            pay,
            None,
            origin(source, "CUSTOMER participates in PAY"),
        )
        .unwrap();
    model
        .add_relation(
            Include,
            pay,
            verify,
            None,
            origin(source, "PAY includes VERIFY"),
        )
        .unwrap();
    model
        .add_relation(
            Extend,
            receipt,
            pay,
            None,
            origin(source, "RECEIPT extends PAY"),
        )
        .unwrap();
    model
}

fn deployment_model(source: &SourceFile) -> deployment::Model {
    use deployment::{ElementKind::*, RelationKind::*};
    let mut model = deployment::Model::default();
    let cloud = model
        .add_element(
            Node,
            "Cloud".into(),
            Some("CLOUD".into()),
            None,
            origin(source, "node CLOUD \"Cloud\""),
        )
        .unwrap();
    let worker = model
        .add_element(
            Node,
            "Worker node".into(),
            Some("WORKER".into()),
            Some(cloud),
            origin(source, "node WORKER \"Worker node\" within CLOUD"),
        )
        .unwrap();
    let app = model
        .add_element(
            Artifact,
            "checkout.wasm".into(),
            Some("APP".into()),
            Some(worker),
            origin(source, "artifact APP \"checkout.wasm\" within WORKER"),
        )
        .unwrap();
    let store = model
        .add_element(
            Node,
            "Data center".into(),
            Some("STORE".into()),
            None,
            origin(source, "node STORE \"Data center\""),
        )
        .unwrap();
    let db = model
        .add_element(
            Artifact,
            "orders.db".into(),
            Some("DB".into()),
            Some(store),
            origin(source, "artifact DB \"orders.db\" within STORE"),
        )
        .unwrap();
    model
        .add_relation(
            DirectedConnection,
            app,
            db,
            Some("TLS".into()),
            origin(source, "APP connects to DB \"TLS\""),
        )
        .unwrap();
    model
}

pub struct ReferenceModels;

impl Frontend for ReferenceModels {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let span = source.full_span();
        let filename = source.path().file_name().and_then(|name| name.to_str());
        let block = match filename {
            Some("class.diagram") => Block::new::<class::Class>(span, class_model(source)),
            Some("object.diagram") => Block::new::<object::Object>(span, object_model(source))
                .with_diagnostics([Diagnostic::at(
                    "Unresolved command",
                    origin(source, "unresolved command").authored,
                )]),
            Some("use-case.diagram") => {
                Block::new::<use_case::UseCase>(span, use_case_model(source))
            }
            Some("deployment.diagram") => {
                Block::new::<deployment::Deployment>(span, deployment_model(source))
            }
            _ => return Err(Diagnostic::at("Unknown fixture", span)),
        };
        Ok(vec![block])
    }
}

pub fn application() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, ReferenceModels);
    app.register_family::<class::Class>().unwrap();
    app.register_family::<object::Object>().unwrap();
    app.register_family::<use_case::UseCase>().unwrap();
    app.register_family::<deployment::Deployment>().unwrap();
    app
}
