use super::routes::Project;
use crate::model::Locale;
pub struct Section {
    pub title: &'static str,
    pub number: &'static str,
    pub anchor: &'static str,
    pub paragraphs: &'static [&'static str],
}
pub struct Research {
    pub programme: &'static str,
    pub pipeline_label: &'static str,
    pub steps: &'static [(&'static str, &'static str)],
    pub evidence_label: &'static str,
    pub evidence: &'static [(&'static str, &'static str)],
}
pub struct Case {
    pub card_meta: &'static str,
    pub card_summary: &'static str,
    pub card_status: &'static str,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub cover: &'static str,
    pub alt: &'static str,
    pub caption: &'static str,
    pub figure: &'static str,
    pub facts: &'static [(&'static str, &'static str)],
    pub sections: &'static [Section],
    pub research: Option<Research>,
    pub links: &'static [(&'static str, &'static str)],
}
pub fn case(locale: Locale, project: Project) -> Case {
    match (locale, project) {
        (Locale::En, Project::PredictiveMaintenance) => Case {
            card_meta: "Software / 2026",
            card_summary: "Monitoring motor condition using vibration data, signal processing and machine learning.",
            card_status: "Ongoing research",
            research: Some(Research {
                programme: "Integrated Smart Factory Trainer Kit",
                pipeline_label: "System overview",
                steps: &[
                    ("01", "Motor vibration sensing"),
                    ("02", "ESP32-C6 data collection"),
                    ("03", "Signal processing and features"),
                    ("04", "Model evaluation"),
                ],
                evidence_label: "Testing and limitations",
                evidence: &[
                    (
                        "Motor testing",
                        "Collected vibration data and motor speed readings under different operating conditions.",
                    ),
                    (
                        "Model testing",
                        "Tested signal features and machine learning methods using reference and experimental data.",
                    ),
                    (
                        "Next steps",
                        "Calibrate motor speed readings and collect verified bearing fault data.",
                    ),
                ],
            }),
            eyebrow: "Project 01 / Software",
            title: "Motor predictive maintenance",
            summary: "Monitoring motor condition using vibration data, signal processing and machine learning.",
            cover: "/projects/motor-monitoring.svg",
            alt: "Illustration of a motor, vibration sensor and signal processing pipeline",
            caption: "System illustration",
            figure: "FIG. 01",
            facts: &[
                ("Category", "Software"),
                ("Status", "Ongoing research"),
                ("Year", "2026"),
                ("Role", "AI Engineer · Research team"),
                (
                    "Tools & methods",
                    "Python · FFT / Welch PSD · Machine learning · ESP32-C6 · ADXL345 · Raspberry Pi",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Context",
                    paragraphs: &[
                        "This project is part of the Integrated Smart Factory Trainer Kit, a research collaboration between UGM and PT Stechoq Robotika Indonesia. It explores how vibration data can be used to monitor motor condition.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "My contribution",
                    paragraphs: &[
                        "I work on sensor data collection, signal processing, feature extraction and machine learning. Our team collected vibration and motor speed data using an accelerometer and an optical sensor, testing different motor settings and sampling rates.",
                        "We also tested wireless data transfer from an ESP32 to a Raspberry Pi and used pulse-width modulation (PWM) settings as labels to test a supervised learning pipeline.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Progress and next steps",
                    paragraphs: &[
                        "We have collected data from the physical motor and tested the training pipeline. The PWM experiment checks whether the pipeline works; it does not validate bearing fault detection. Further work includes speed calibration, collecting labeled data from healthy and faulty bearings, and testing the integrated gateway.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::En, Project::Ratze) => Case {
            card_meta: "Robotics / 2025",
            card_summary: "Electronics design and testing for a mobile robot designed to use reinforcement learning to navigate a maze.",
            card_status: "May–Sep 2025",
            research: None,
            eyebrow: "Project 02 / Robotics",
            title: "RaTZe maze-solving robot",
            summary: "Electronics design and testing for a mobile robot designed to use reinforcement learning to navigate a maze.",
            cover: "/projects/ratze.svg",
            alt: "Concept illustration of a small wheeled robot navigating a maze",
            caption: "Robot concept illustration",
            figure: "FIG. 02",
            facts: &[
                ("Category", "Robotics"),
                ("Status", "May–Sep 2025"),
                ("Year", "2025"),
                ("Role", "Electronics Division · Elins Research Club UGM"),
                (
                    "Tools & methods",
                    "PCB design · Soldering · Wiring · Sensor and actuator integration",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Context",
                    paragraphs: &[
                        "RaTZe is a robotics project at Elins Research Club UGM. The team explored reinforcement learning to help a mobile robot navigate a maze.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "My contribution",
                    paragraphs: &[
                        "I contributed to PCB design and preparation, soldering, wiring, sensor and actuator integration, and hardware testing.",
                        "I worked with the mechanical and control teams to integrate the electronics into the robot.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::En, Project::Environmental) => Case {
            card_meta: "Embedded systems / 2026",
            card_summary: "Using environmental sensor data to forecast changes and identify unusual readings.",
            card_status: "Development paused",
            research: Some(Research {
                programme: "Integrated Smart Factory Trainer Kit",
                pipeline_label: "System overview",
                steps: &[
                    ("01", "Environmental sensor readings"),
                    ("02", "Embedded data collection"),
                    ("03", "Gateway data processing"),
                    ("04", "Forecasting and anomaly detection"),
                ],
                evidence_label: "Testing and limitations",
                evidence: &[
                    (
                        "System design",
                        "The embedded device collects data; the gateway processes it.",
                    ),
                    (
                        "Model testing",
                        "Tested forecasting and anomaly detection methods using reference or simulated data.",
                    ),
                    (
                        "Testing limits",
                        "Field accuracy and gas leak detection have not been validated.",
                    ),
                ],
            }),
            eyebrow: "Project 03 / Embedded systems",
            title: "Environmental forecasting & anomaly monitoring",
            summary: "Using environmental sensor data to forecast changes and identify unusual readings.",
            cover: "/projects/environment.svg",
            alt: "Illustration of sensor signals moving from an embedded node into a processing pipeline",
            caption: "Data flow illustration",
            figure: "FIG. 03",
            facts: &[
                ("Category", "Embedded systems"),
                ("Status", "Development paused"),
                ("Year", "2026"),
                ("Role", "AI Engineer · Research team"),
                (
                    "Tools & methods",
                    "Python · ESP32 · Raspberry Pi · Sensor data analysis",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Context",
                    paragraphs: &[
                        "This part of the smart factory trainer project explores how environmental sensor data can support monitoring and forecasting.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "My contribution",
                    paragraphs: &[
                        "I worked on data preprocessing, feature extraction and model testing. The ESP32 collects sensor data and performs basic checks. The Raspberry Pi prepares the data for time-series analysis, forecasting and anomaly detection.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Progress and next steps",
                    paragraphs: &[
                        "Development was paused in October 2026 after prototype development and reference-data testing. Forecasting accuracy in real conditions and physical gas leak detection have not been validated.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::En, Project::SensorHealth) => Case {
            card_meta: "Embedded systems / 2026",
            card_summary: "Checking sensor readings for noise, drift and invalid data to assess their reliability.",
            card_status: "Prototype and reference testing",
            research: Some(Research {
                programme: "Integrated Smart Factory Trainer Kit",
                pipeline_label: "System overview",
                steps: &[
                    ("01", "Sensor readings"),
                    ("02", "Data quality checks"),
                    ("03", "Error and drift analysis"),
                    ("04", "Sensor health assessment"),
                ],
                evidence_label: "Testing and limitations",
                evidence: &[
                    (
                        "Software checks",
                        "Checks identify invalid readings and flag uncertain results.",
                    ),
                    (
                        "Reference-data testing",
                        "Tested noise, drift and calibration methods using historical and reference data.",
                    ),
                    (
                        "Testing limits",
                        "Physical calibration and sensor lifetime prediction have not been validated.",
                    ),
                ],
            }),
            eyebrow: "Project 04 / Embedded systems",
            title: "Sensor health & measurement quality",
            summary: "Checking sensor readings for noise, drift and invalid data to assess their reliability.",
            cover: "/projects/sensor-health.svg",
            alt: "Illustration of sensor readings, quality checks and measurement errors",
            caption: "Sensor quality illustration",
            figure: "FIG. 04",
            facts: &[
                ("Category", "Embedded systems"),
                ("Status", "Prototype and reference testing"),
                ("Year", "2026"),
                ("Role", "AI Engineer · Research team"),
                (
                    "Tools & methods",
                    "Python · Data quality · Anomaly detection · Reference data",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Context",
                    paragraphs: &[
                        "This part of the smart factory trainer project focuses on sensor reliability. It checks whether a reading can be trusted before the data is used for further analysis.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "My contribution",
                    paragraphs: &[
                        "I worked on methods to identify noise, drift and invalid readings using historical data, comparisons between similar sensors, and reference datasets. I also explored calibration errors.",
                        "When the available data is insufficient, the system can mark sensor health as unknown.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Progress and next steps",
                    paragraphs: &[
                        "The software has been tested with reference data. Physical calibration and testing with real sensor faults are still needed. Sensor lifetime prediction is not part of the current implementation.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::En, Project::Portfolio) => Case {
            card_meta: "Software / 2026",
            card_summary: "A responsive portfolio with interactive graphics, accessible navigation and static hosting.",
            card_status: "Published",
            research: None,
            eyebrow: "Project 05 / Software",
            title: "Personal portfolio website",
            summary: "A responsive portfolio with interactive graphics, accessible navigation and static hosting.",
            cover: "/projects/portfolio.svg",
            alt: "Illustrative browser window with a typographic layout and curved wireframe",
            caption: "Website illustration",
            figure: "FIG. 05",
            facts: &[
                ("Category", "Software"),
                ("Status", "Published"),
                ("Year", "2026"),
                ("Role", "Project owner · AI-assisted development"),
                (
                    "Tools & methods",
                    "Rust · WebAssembly · Askama · CSS · Canvas · Nginx",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Context",
                    paragraphs: &[
                        "I developed this portfolio with AI assistance to share my projects and experience.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "Implementation",
                    paragraphs: &[
                        "I defined the design, content and hosting requirements and reviewed the implementation. Originally built with Next.js, the site now uses Rust and WebAssembly, with responsive layouts, Canvas graphics, keyboard navigation and reduced-motion support.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Deployment",
                    paragraphs: &[
                        "The website is self-hosted as a static site. Updates are tested before release, with integrity checks and the option to restore an earlier version.",
                    ],
                },
            ],
            links: &[("https://portfolio.greyghst.my.id/", "Live website")],
        },
        (Locale::Id, Project::PredictiveMaintenance) => Case {
            card_meta: "Perangkat lunak / 2026",
            card_summary: "Pemantauan kondisi motor menggunakan data getaran, pengolahan sinyal, dan machine learning.",
            card_status: "Riset berlangsung",
            research: Some(Research {
                programme: "Integrated Smart Factory Trainer Kit",
                pipeline_label: "Gambaran sistem",
                steps: &[
                    ("01", "Pengukuran getaran motor"),
                    ("02", "Pengambilan data ESP32-C6"),
                    ("03", "Pengolahan sinyal dan fitur"),
                    ("04", "Evaluasi model"),
                ],
                evidence_label: "Pengujian dan batasan",
                evidence: &[
                    (
                        "Pengujian motor",
                        "Mengambil data getaran dan kecepatan motor pada berbagai kondisi operasi.",
                    ),
                    (
                        "Pengujian model",
                        "Menguji fitur sinyal dan metode machine learning dengan data referensi dan eksperimen.",
                    ),
                    (
                        "Langkah berikutnya",
                        "Mengalibrasi pembacaan kecepatan motor dan mengumpulkan data kerusakan bearing yang terverifikasi.",
                    ),
                ],
            }),
            eyebrow: "Proyek 01 / Perangkat lunak",
            title: "Predictive maintenance motor",
            summary: "Pemantauan kondisi motor menggunakan data getaran, pengolahan sinyal, dan machine learning.",
            cover: "/projects/motor-monitoring.svg",
            alt: "Ilustrasi motor, sensor getaran, dan alur pengolahan sinyal",
            caption: "Ilustrasi sistem",
            figure: "FIG. 01",
            facts: &[
                ("Kategori", "Perangkat lunak"),
                ("Status", "Riset berlangsung"),
                ("Tahun", "2026"),
                ("Peran", "AI Engineer · Tim riset"),
                (
                    "Alat & metode",
                    "Python · FFT / Welch PSD · Machine learning · ESP32-C6 · ADXL345 · Raspberry Pi",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Konteks",
                    paragraphs: &[
                        "Proyek ini merupakan bagian dari Integrated Smart Factory Trainer Kit, kolaborasi riset UGM dan PT Stechoq Robotika Indonesia. Riset ini mempelajari penggunaan data getaran untuk memantau kondisi motor.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "Kontribusi saya",
                    paragraphs: &[
                        "Saya mengerjakan pengambilan data sensor, pengolahan sinyal, ekstraksi fitur, dan machine learning. Tim kami mengambil data getaran dan kecepatan motor menggunakan akselerometer serta sensor optik, dengan menguji berbagai pengaturan motor dan laju pengambilan sampel.",
                        "Kami juga menguji pengiriman data nirkabel dari ESP32 ke Raspberry Pi dan menggunakan pengaturan pulse-width modulation (PWM) sebagai label untuk menguji alur supervised learning.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Progres dan langkah berikutnya",
                    paragraphs: &[
                        "Kami telah mengambil data dari motor fisik dan menguji alur pelatihan model. Eksperimen PWM menguji apakah alur tersebut berfungsi, bukan memvalidasi deteksi kerusakan bearing. Pekerjaan selanjutnya meliputi kalibrasi kecepatan, pengambilan data berlabel dari bearing normal dan rusak, serta pengujian gateway terintegrasi.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::Id, Project::Ratze) => Case {
            card_meta: "Robotika / 2025",
            card_summary: "Desain dan pengujian elektronika untuk robot yang dirancang menggunakan reinforcement learning guna menavigasi labirin.",
            card_status: "Mei–Sep 2025",
            research: None,
            eyebrow: "Proyek 02 / Robotika",
            title: "Robot pemecah labirin RaTZe",
            summary: "Desain dan pengujian elektronika untuk robot yang dirancang menggunakan reinforcement learning guna menavigasi labirin.",
            cover: "/projects/ratze.svg",
            alt: "Ilustrasi konsep robot beroda yang menavigasi labirin",
            caption: "Ilustrasi konsep robot",
            figure: "FIG. 02",
            facts: &[
                ("Kategori", "Robotika"),
                ("Status", "Mei–Sep 2025"),
                ("Tahun", "2025"),
                ("Peran", "Divisi Elektronika · Elins Research Club UGM"),
                (
                    "Alat & metode",
                    "Desain PCB · Penyolderan · Pengkabelan · Integrasi sensor dan aktuator",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Konteks",
                    paragraphs: &[
                        "RaTZe merupakan proyek robotika di Elins Research Club UGM. Tim mempelajari reinforcement learning untuk membantu robot menavigasi labirin.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "Kontribusi saya",
                    paragraphs: &[
                        "Saya berkontribusi dalam desain dan persiapan PCB, penyolderan, pengkabelan, integrasi sensor dan aktuator, serta pengujian perangkat keras.",
                        "Saya bekerja sama dengan tim mekanik dan kontrol untuk mengintegrasikan elektronika ke robot.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::Id, Project::Environmental) => Case {
            card_meta: "Sistem embedded / 2026",
            card_summary: "Menggunakan data sensor lingkungan untuk memprediksi perubahan dan mengenali pembacaan yang tidak biasa.",
            card_status: "Pengembangan dihentikan sementara",
            research: Some(Research {
                programme: "Integrated Smart Factory Trainer Kit",
                pipeline_label: "Gambaran sistem",
                steps: &[
                    ("01", "Pembacaan sensor lingkungan"),
                    ("02", "Pengambilan data perangkat embedded"),
                    ("03", "Pengolahan data di gateway"),
                    ("04", "Prediksi dan deteksi anomali"),
                ],
                evidence_label: "Pengujian dan batasan",
                evidence: &[
                    (
                        "Desain sistem",
                        "Perangkat embedded mengambil data, lalu gateway mengolahnya.",
                    ),
                    (
                        "Pengujian model",
                        "Menguji metode prediksi dan deteksi anomali menggunakan data referensi atau simulasi.",
                    ),
                    (
                        "Batasan pengujian",
                        "Akurasi di lapangan dan deteksi kebocoran gas belum divalidasi.",
                    ),
                ],
            }),
            eyebrow: "Proyek 03 / Sistem embedded",
            title: "Prediksi lingkungan & pemantauan anomali",
            summary: "Menggunakan data sensor lingkungan untuk memprediksi perubahan dan mengenali pembacaan yang tidak biasa.",
            cover: "/projects/environment.svg",
            alt: "Ilustrasi alur sinyal sensor dari perangkat embedded ke proses pengolahan",
            caption: "Ilustrasi alur data",
            figure: "FIG. 03",
            facts: &[
                ("Kategori", "Sistem embedded"),
                ("Status", "Pengembangan dihentikan sementara"),
                ("Tahun", "2026"),
                ("Peran", "AI Engineer · Tim riset"),
                (
                    "Alat & metode",
                    "Python · ESP32 · Raspberry Pi · Analisis data sensor",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Konteks",
                    paragraphs: &[
                        "Bagian proyek trainer smart factory ini mempelajari penggunaan data sensor lingkungan untuk pemantauan dan prediksi.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "Kontribusi saya",
                    paragraphs: &[
                        "Saya mengerjakan prapemrosesan data, ekstraksi fitur, dan pengujian model. ESP32 mengambil data sensor dan melakukan pemeriksaan dasar. Raspberry Pi menyiapkan data untuk analisis deret waktu, prediksi, dan deteksi anomali.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Progres dan langkah berikutnya",
                    paragraphs: &[
                        "Pengembangan dihentikan sementara pada Oktober 2026 setelah pengembangan prototipe dan pengujian data referensi. Akurasi prediksi pada kondisi nyata dan deteksi kebocoran gas secara fisik belum divalidasi.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::Id, Project::SensorHealth) => Case {
            card_meta: "Sistem embedded / 2026",
            card_summary: "Memeriksa noise, drift, dan data tidak valid untuk menilai keandalan pembacaan sensor.",
            card_status: "Pengujian prototipe dan data referensi",
            research: Some(Research {
                programme: "Integrated Smart Factory Trainer Kit",
                pipeline_label: "Gambaran sistem",
                steps: &[
                    ("01", "Pembacaan sensor"),
                    ("02", "Pemeriksaan kualitas data"),
                    ("03", "Analisis kesalahan dan drift"),
                    ("04", "Penilaian kondisi sensor"),
                ],
                evidence_label: "Pengujian dan batasan",
                evidence: &[
                    (
                        "Pemeriksaan perangkat lunak",
                        "Pemeriksaan mengenali pembacaan tidak valid dan menandai hasil yang belum pasti.",
                    ),
                    (
                        "Pengujian data referensi",
                        "Menguji metode terkait noise, drift, dan kalibrasi menggunakan data historis serta referensi.",
                    ),
                    (
                        "Batasan pengujian",
                        "Kalibrasi fisik dan prediksi usia pakai sensor belum divalidasi.",
                    ),
                ],
            }),
            eyebrow: "Proyek 04 / Sistem embedded",
            title: "Kondisi sensor & kualitas pengukuran",
            summary: "Memeriksa noise, drift, dan data tidak valid untuk menilai keandalan pembacaan sensor.",
            cover: "/projects/sensor-health.svg",
            alt: "Ilustrasi pembacaan sensor, pemeriksaan kualitas, dan kesalahan pengukuran",
            caption: "Ilustrasi kualitas sensor",
            figure: "FIG. 04",
            facts: &[
                ("Kategori", "Sistem embedded"),
                ("Status", "Pengujian prototipe dan data referensi"),
                ("Tahun", "2026"),
                ("Peran", "AI Engineer · Tim riset"),
                (
                    "Alat & metode",
                    "Python · Kualitas data · Deteksi anomali · Data referensi",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Konteks",
                    paragraphs: &[
                        "Bagian proyek trainer smart factory ini berfokus pada keandalan sensor. Sistem memeriksa apakah pembacaan dapat dipercaya sebelum data digunakan untuk analisis lebih lanjut.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "Kontribusi saya",
                    paragraphs: &[
                        "Saya mengerjakan metode untuk mengenali noise, drift, dan pembacaan tidak valid menggunakan data historis, perbandingan antarsensor sejenis, dan data referensi. Saya juga mempelajari kesalahan kalibrasi.",
                        "Jika data tidak mencukupi, sistem dapat menandai kondisi sensor sebagai belum diketahui.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Progres dan langkah berikutnya",
                    paragraphs: &[
                        "Perangkat lunak telah diuji dengan data referensi. Kalibrasi fisik dan pengujian menggunakan kerusakan sensor nyata masih diperlukan. Prediksi usia pakai sensor belum menjadi bagian dari implementasi saat ini.",
                    ],
                },
            ],
            links: &[],
        },
        (Locale::Id, Project::Portfolio) => Case {
            card_meta: "Perangkat lunak / 2026",
            card_summary: "Portofolio responsif dengan grafis interaktif, navigasi yang mudah diakses, dan hosting statis.",
            card_status: "Dipublikasikan",
            research: None,
            eyebrow: "Proyek 05 / Perangkat lunak",
            title: "Website portofolio pribadi",
            summary: "Portofolio responsif dengan grafis interaktif, navigasi yang mudah diakses, dan hosting statis.",
            cover: "/projects/portfolio.svg",
            alt: "Ilustrasi jendela browser dengan tata letak tipografi dan wireframe",
            caption: "Ilustrasi website",
            figure: "FIG. 05",
            facts: &[
                ("Kategori", "Perangkat lunak"),
                ("Status", "Dipublikasikan"),
                ("Tahun", "2026"),
                ("Peran", "Pemilik proyek · Pengembangan dengan bantuan AI"),
                (
                    "Alat & metode",
                    "Rust · WebAssembly · Askama · CSS · Canvas · Nginx",
                ),
            ],
            sections: &[
                Section {
                    anchor: "part-1",
                    number: "01",
                    title: "Konteks",
                    paragraphs: &[
                        "Saya mengembangkan portofolio ini dengan bantuan AI untuk membagikan proyek dan pengalaman saya.",
                    ],
                },
                Section {
                    anchor: "part-2",
                    number: "02",
                    title: "Implementasi",
                    paragraphs: &[
                        "Saya menentukan desain, konten, dan kebutuhan hosting serta meninjau implementasinya. Awalnya menggunakan Next.js, website ini kini memakai Rust dan WebAssembly, dengan tata letak responsif, grafis Canvas, navigasi keyboard, dan dukungan pengurangan animasi.",
                    ],
                },
                Section {
                    anchor: "part-3",
                    number: "03",
                    title: "Deployment",
                    paragraphs: &[
                        "Website statis ini dihosting secara mandiri. Pembaruan diuji sebelum dirilis, dengan pemeriksaan integritas dan opsi mengembalikan versi sebelumnya.",
                    ],
                },
            ],
            links: &[("https://portfolio.greyghst.my.id/", "Buka website")],
        },
    }
}
