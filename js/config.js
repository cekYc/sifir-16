(function () {
  window.SifirSim = window.SifirSim || {};

  const TARGET_HI_ROWS = [
    [1, 0, 1, 0, 0, 1, 0, 0], // Row 0: H top + i dot
    [1, 0, 1, 0, 0, 0, 0, 0], // Row 1: H upper + gap under dot
    [1, 1, 1, 0, 1, 1, 0, 0], // Row 2: H bar + i top serif
    [1, 0, 1, 0, 0, 1, 0, 0], // Row 3: H lower + i stem
    [1, 0, 1, 0, 1, 1, 1, 0], // Row 4: H bottom + i base serif
  ];

  const DEFAULT_ROM = {
    '00': {
      code: '00',
      label: 'Boşluk',
      symbol: ' ',
      rows: [
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
      ],
    },
    '01': {
      code: '01',
      label: 'H',
      symbol: 'H',
      rows: [
        [1, 0, 1, 0],
        [1, 0, 1, 0],
        [1, 1, 1, 0],
        [1, 0, 1, 0],
        [1, 0, 1, 0],
      ],
    },
    '10': {
      code: '10',
      label: 'i',
      symbol: 'i',
      rows: [
        [0, 1, 0, 0],
        [0, 0, 0, 0],
        [1, 1, 0, 0],
        [0, 1, 0, 0],
        [1, 1, 1, 0],
      ],
    },
    '11': {
      code: '11',
      label: '!',
      symbol: '!',
      rows: [
        [0, 1, 0, 0],
        [0, 1, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 0, 0],
        [0, 1, 0, 0],
      ],
    },
  };

  const STEPS = [
    {
      id: 'step1',
      index: 1,
      shortNum: '1',
      tabTitle: 'İlk Kıvılcım',
      eyebrow: 'ADIM 1 / 6 — ELEKTRİK VE IŞIK',
      title: 'İlk Kıvılcım: Tek Bir Bit',
      universe:
        'Evrende hiçbir programlama dili, derleyici, işletim sistemi veya alfabe yok. Karşında sadece simsiyah bir ekran, tek bir kablo ve 0 / 1 konumuna geçebilen tek bir elektrik anahtarı var.',
      why:
        'Ekrana "Hi" yazdırmadan önce en temel soruyu çözmeliyiz: Simsiyah bir ekranda tek bir ışık noktasını bile nasıl var ederiz? 0 akımın yokluğu (karanlık), 1 ise akımın varlığıdır (ışık).',
      invention: {
        layerName: 'Katman 1 — Bit ve Piksel',
        title: 'Bit (0 / 1) ve Piksel',
        desc:
          'Evrendeki en küçük bilgi birimini icat ettin: Bit! Bilgisayarlar aslında harf ya da sayı bilmez; yalnızca elektriğin yokluğunu (0) ve varlığını (1) bilir. Ekranda yaktığın bu tek noktaya ise Piksel diyoruz.',
      },
    },
    {
      id: 'step2',
      index: 2,
      shortNum: '2',
      tabTitle: 'Bir Satır Işık',
      eyebrow: 'ADIM 2 / 6 — 8 BİT = 1 BAYT',
      title: 'Bir Satır Işık: Yan Yana 8 Bit',
      universe:
        'Artık 1 pikseli yakabiliyoruz. Şimdi yan yana 8 tane ışık noktası ve her birine doğrudan bağlı 8 ayrı elektrik anahtarı yerleştirdik.',
      why:
        'Tek bir nokta ile şekil çizilemez. 8 biti yan yana getirerek ilk kez bir "desen" oluşturacağız. Bu satır, birazdan çizeceğimiz "Hi" yazısının en üst kesiti olacak!',
      invention: {
        layerName: 'Katman 2 — 8 Bit (1 Bayt)',
        title: 'Bit Dizisi (1 Bayt = 8 Bit)',
        desc:
          '8 adet 0 ve 1’i yan yana dizerek ilk görsel desenimizi oluşturduk. Bilgisayar tarihinde 8 bitlik bu gruba özel bir ad verilir: 1 Bayt (Byte). Artık bir ekran satırını 1 baytlık veriyle tarif edebiliyoruz.',
      },
    },
    {
      id: 'step3',
      index: 3,
      shortNum: '3',
      tabTitle: 'Piksel Izgarası',
      eyebrow: 'ADIM 3 / 6 — EKRAN BELLEĞİ (BITMAP)',
      title: 'İki Boyutlu Ekran: 40 Bit ile Ham "Hi"',
      universe:
        'Az önceki 8 bitlik satırdan 5 tanesini alt alta dizdik: 8 sütun × 5 satır = 40 piksel, 40 ayrı anahtar. Hâlâ ortada "H" veya "i" harfi diye bir kavram yok!',
      why:
        'Bir harf hem genişliğe hem yüksekliğe sahiptir. Şimdi sadece ham 0 ve 1 anahtarlarını kullanarak simsiyah ekranda "Hi" şeklini bizzat çizeceksin — ve bunu elle yapmanın ne kadar zahmetli olduğunu kendi gözlerinle göreceksin.',
      invention: {
        layerName: 'Katman 3 — Piksel Matrisi (Bitmap)',
        title: 'Ekran Belleği (Framebuffer / Bitmap)',
        desc:
          'Simsiyah ekranda ilk kez "Hi" belirdi! Ama çok kritik bir gerçek var: Makine hâlâ "Hi" yazdığını bilmiyor; sadece 40 lambanın hangisinin 1, hangisinin 0 olduğunu biliyor. Ekrandaki her yazı aslında bir piksel resmidir.',
      },
    },
    {
      id: 'step4',
      index: 4,
      shortNum: '4',
      tabTitle: 'Adres ve Bellek',
      eyebrow: 'ADIM 4 / 6 — İKİLİ ADRESLEME VE RAM',
      title: 'Kablo Krizini Çözmek: Adres + Veri Yolu',
      universe:
        '40 ayrı kablo gitti! Yerine sadece 3 bitlik bir Adres Yolu (hangi satır?), 8 bitlik tek bir Veri Yolu (hangi pikseller?) ve her satırı aklında tutan bir Bellek (RAM) icat ettik.',
      why:
        '40 piksel için 40 kablo çekebildik ama 1 milyon piksellik bir ekrana 1 milyon kablo çekemeyiz! Aynı 8 veri kablosunu tekrar tekrar kullanıp, 3 bitlik ikili sayılarla (000–100) hangi satıra yazacağımızı seçeceğiz.',
      invention: {
        layerName: 'Katman 4 — Adresleme, Veri Yolu ve Bellek',
        title: 'İkili Sayılar, Veri Yolu (Bus) ve Bellek (RAM)',
        desc:
          'Kablo sayısını 40’tan 11’e (3 adres + 8 veri) düşürdük! Üstelik bir satıra yazıp başka satıra geçtiğinde eski satır sönmedi çünkü Bellek (Latch/RAM) son durumu kilitledi. Modern tüm ekran kartları hâlâ bu mantıkla çalışır.',
      },
    },
    {
      id: 'step5',
      index: 5,
      shortNum: '5',
      tabTitle: 'Kendi Alfabemiz',
      eyebrow: 'ADIM 5 / 6 — KODLAMA VE FONT ROM',
      title: 'Kendi Alfabemiz: 2-Bit Karakter Kodlaması',
      universe:
        'Madem ASCII veya Unicode yok, kendi mini alfabemizi icat ettik! H ve i şekillerinin 4×5 piksel kalıplarını kalıcı Kalıp Belleğine (Font ROM) kaydettik ve her birine 2 bitlik kod verdik: 01 = H, 10 = i.',
      why:
        'Her seferinde "H" için 20 piksel tek tek girmekten yorulduk. Ekranı Sol (0) ve Sağ (1) iki kutuya böldük. Şimdi sadece 1 bit konum + 2 bit sembol kodu gönderip gerisini ROM çözücüye bırakacağız!',
      invention: {
        layerName: 'Katman 5 — Karakter Kodlaması & Font',
        title: 'Karakter Kodlaması (ASCII Fikri) ve Soyutlama',
        desc:
          'İnanılmaz bir sıçrama yaptık: 40 bit yerine yalnızca 01 ve 10 (toplam 4 bit!) göndererek ekrana "Hi" yazdırdık. Gerçek dünyada buna ASCII / Unicode kodlaması ve Font (Yazı Tipi) denir — bilgisayar "harf" kavramını işte böyle kazanır!',
      },
    },
    {
      id: 'step6',
      index: 6,
      shortNum: '6',
      tabTitle: 'İlk Program',
      eyebrow: 'ADIM 6 / 6 — MAKİNE KODU VE SAAT',
      title: 'İlk Program: Kendi Kendine "Hi" Yazdıran Makine',
      universe:
        'Artık 4 bitlik komutları sırayla okuyabilen minik bir İşlemci Prototipimiz (CPU), otomatik ilerleyen İmleç ve her tıkta sıradaki satırı çalıştıran bir Saat (Clock) var.',
      why:
        '5. adımda düğmelere hâlâ biz elle bastık. Şimdi 0 ve 1’lerden oluşan 3 satırlık bir komut listesi (Makine Kodu) yazıp belleğe koyacağız; Saat çalıştığında makine biz dokunmadan kendi kendine ekrana "Hi" yazdıracak!',
      invention: {
        layerName: 'Katman 6 — Makine Kodu ve İşlemci Saati',
        title: 'İlk Makine Kodu Programı (CPU + Clock)',
        desc:
          'TEBRİKLER! Sıfır teknolojiyle başlayıp ilk programını yazdın ve çalıştırdın. 01 01 (YAZ H), 01 10 (YAZ i), 00 00 (DUR) — hiçbir derleyici veya dil olmadan saf 0 ve 1 ile bir makineye emir verdin!',
      },
    },
    {
      id: 'sandbox',
      index: 7,
      shortNum: '★',
      tabTitle: 'Serbest Lab',
      eyebrow: 'SERBEST LABORATUVAR — 4 KARAKTERLİK GENİŞ EKRAN',
      title: 'Kendi Sembollerini ve Programını Tasarla',
      universe:
        'Hedef 1’de sıfırdan icat ettiğin bütün donanım elinin altında — üstelik 16×5 (4 karakterlik) geniş ekran, düzenlenebilir Font ROM ve 8 satırlık döngülü Program Belleği ile!',
      why:
        'Yeni hedeflere geçmeden önce icat ettiğin makinenin sınırlarını test et: kendi sembollerini (kalp, ünlem, harf) çiz, döngü (11 00) komutuyla yanıp sönen animasyonlar yap!',
      invention: null,
    },
  ];

  const ROADMAP = [
    {
      num: 'Hedef 1',
      status: 'current',
      tag: 'ŞU AN BURADAYIZ',
      title: 'Simsiyah Ekrana "Hi" Yazdırmak',
      desc: 'Sadece 0 ve 1 ile başlayıp piksel, bayt, bitmap, ikili adresleme, bellek, kendi alfabemiz (ROM) ve ilk makine kodu programımızı icat etmek.',
    },
    {
      num: 'Hedef 2',
      status: 'upcoming',
      tag: 'SIRADAKİ HEDEF',
      title: 'Mantık Kapıları: Karar Veren Elektrik',
      desc: 'ROM ve çözücünün içini açıp NOT, AND, OR, XOR kapılarını sıfırdan kurmak — elektriğin nasıl "düşündüğünü" anlamak.',
    },
    {
      num: 'Hedef 3',
      status: 'upcoming',
      tag: 'GELECEK',
      title: 'İlk Hesaplama: 1 + 1 = 2 Yapan Devre',
      desc: 'Mantık kapılarını birleştirip Yarım Toplayıcı, Tam Toplayıcı ve ilk Aritmetik Mantık Birimini (ALU) inşa etmek.',
    },
    {
      num: 'Hedef 4',
      status: 'upcoming',
      tag: 'GELECEK',
      title: 'Klavye ve Etkileşim: Makineyle Konuşmak',
      desc: 'Dış dünyadan 0 ve 1 sinyalleri (tuş basımı) alıp ekrana anlık yazı yazan ilk girdi-çıktı döngüsü.',
    },
    {
      num: 'Hedef 5',
      status: 'upcoming',
      tag: 'GELECEK',
      title: 'İlk Derleyici (Assembler) ve Mini İşletim Sistemi',
      desc: '01 01 yazmaktan kurtulup "PRINT H" gibi insan okunur komutları 0 ve 1’e çeviren ilk çeviriciyi ve çoklu program yöneticisini kurmak.',
    },
  ];

  function toBinary(num, bits) {
    return num.toString(2).padStart(bits, '0');
  }

  function cloneGrid(grid) {
    return grid.map((row) => row.slice());
  }

  function createEmptyGrid(rows, cols) {
    return Array.from({ length: rows }, () => Array(cols).fill(0));
  }

  function rowMatches(rowA, rowB) {
    if (!rowA || !rowB || rowA.length !== rowB.length) return false;
    for (let i = 0; i < rowA.length; i++) {
      if (rowA[i] !== rowB[i]) return false;
    }
    return true;
  }

  function gridMatches(gridA, gridB) {
    if (!gridA || !gridB || gridA.length !== gridB.length) return false;
    for (let r = 0; r < gridA.length; r++) {
      if (!rowMatches(gridA[r], gridB[r])) return false;
    }
    return true;
  }

  window.SifirSim.Config = {
    TARGET_HI_ROWS,
    DEFAULT_ROM,
    STEPS,
    ROADMAP,
    toBinary,
    cloneGrid,
    createEmptyGrid,
    rowMatches,
    gridMatches,
  };
})();
