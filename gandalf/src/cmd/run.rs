use actix_cloud::{
    actix_web::{
        App, HttpMessage as _, HttpServer,
        dev::{ServiceRequest, ServiceResponse, fn_service},
        middleware::{self, from_fn},
        web::{Data, scope},
    },
    build_router,
    logger::Logger,
    request,
    security::SecurityHeader,
    tracing::{info, warn},
    tracing_actix_web::TracingLogger,
    utils,
};
use actix_files::NamedFile;

use crate::{
    Cli,
    api::{
        Gandalf, RealIP, TRACE_HEADER, TracingMiddleware, error_middleware, new_api, new_wellknown,
    },
    cmd::init,
};

fn print_cover() {
    println!("   ______                __      ______");
    println!("  / ____/___ _____  ____/ /___ _/ / __/");
    println!(" / / __/ __ `/ __ \\/ __  / __ `/ / /_  ");
    println!("/ /_/ / /_/ / / / / /_/ / /_/ / / __/  ");
    println!("\\____/\\__,_/_/ /_/\\__,_/\\__,_/_/_/     \n");
}

pub async fn command(cli: &Cli, logger: Option<Logger>, skip_cover: bool) {
    if !skip_cover {
        print_cover();
    }

    let init_info = init(cli, logger).await;
    if !init_info.config.recaptcha.enable {
        warn!("Recaptcha is disabled, for debugging purpose only")
    }
    if !init_info.config.listen.ssl && !init_info.config.proxy.enable {
        warn!("SSL is not enabled, your traffic is at risk")
    }

    let mut worker = init_info.config.listen.worker;
    if worker == 0 {
        worker = num_cpus::get_physical();
    }
    let mut front_header = SecurityHeader::default();
    if init_info.config.listen.ssl {
        front_header.set_default_hsts();
    }
    let back_header = front_header.clone();
    front_header.content_security_policy = init_info.config.header.csp.clone();

    // run server
    let state = init_info.state.build();
    let gandalf = Data::new(Gandalf {
        db: init_info.db,
        config: init_info.config,
        cli: cli.clone(),
    });

    let server = HttpServer::new({
        let state = state.clone();
        let gandalf = gandalf.clone();
        move || {
            App::new()
                .service(
                    scope("/api")
                        .configure(build_router(new_api()))
                        .wrap(back_header.clone().build()),
                )
                .service(
                    scope("/.well-known")
                        .configure(build_router(new_wellknown()))
                        .wrap(back_header.clone().build()),
                )
                .service(
                    actix_files::Files::new("/", "./assets")
                        .index_file("index.html")
                        .default_handler(fn_service(|req: ServiceRequest| async {
                            let (req, _) = req.into_parts();
                            let file = NamedFile::open_async("./assets/index.html").await?;
                            let res = file.into_response(&req);
                            Ok(ServiceResponse::new(req, res))
                        })),
                )
                .wrap(front_header.clone().build())
                .wrap(
                    request::Middleware::new()
                        .trace_header(TRACE_HEADER)
                        .real_ip(|req| req.extensions().get::<RealIP>().unwrap().0.to_owned()),
                )
                .wrap(from_fn(error_middleware))
                .wrap(TracingLogger::<TracingMiddleware>::new())
                .wrap(middleware::Compress::default())
                .app_data(state.clone())
                .app_data(gandalf.clone())
        }
    })
    .workers(worker);

    let address = &gandalf.config.listen.address;
    let server = if gandalf.config.listen.ssl {
        server
            .bind_rustls_0_23(
                address,
                utils::load_rustls_config(
                    gandalf.config.listen.ssl_cert.clone().unwrap(),
                    gandalf.config.listen.ssl_key.clone().unwrap(),
                )
                .unwrap(),
            )
            .unwrap()
            .run()
    } else {
        server.bind(address).unwrap().run()
    };
    info!("Listening on {address}");
    state.server.start(server).await.unwrap();
}
