// Locally indexed videos have fixed, checked destinations. The language model
// never supplies a link, embed code or markup to the page.
const curated = [
  [
    'phone|smartphone|pixel|android apps|phone basics',
    '98X7Rw2_cCo',
    'Find messages and photos on a Pixel phone',
    'Google Help',
  ],
  [
    'phone|smartphone|pixel|android apps|phone basics',
    'uoSf0fSs0aQ',
    'अपने Pixel फ़ोन पर मैसेज और फ़ोटो ढूंढें',
    'Google Help',
    'hi',
  ],
  [
    'chores|laundry|wash clothes|washing clothes|washing machine|housework',
    'UQtiAKw6zXk',
    'How to do laundry',
    'Tide',
  ],
  [
    'chores|shared tasks|share chores|split chores|housework|household chores',
    't3Oil2AUqIU',
    'Share household tasks with Fair Play cards',
    'Hello Sunshine',
  ],
  [
    'vehicle|car care|car maintenance|car checks|pre drive|pre trip|vehicle maintenance|vehicle care',
    'ePHrKk5rJ9Q',
    'Five checks before you drive',
    'Maruti Suzuki Service',
  ],
  ['tyre|tyres|tire|tires|tyre safety', 'G1PnAYolJTw', 'Tyre safety', 'Maruti Suzuki Service'],
  [
    'commute|fuel cost|fuel costs|mileage|fuel economy|petrol cost|fuel budget',
    'BXYkMUkDnZ0',
    'What mileage claims mean',
    'Maruti Suzuki Service',
  ],
  [
    'fuel efficiency|improve mileage|save petrol|save fuel',
    '25L_3GYF_8k',
    'Improving your car’s mileage',
    'Maruti Suzuki Service',
  ],
  ['javascript|js', 'DHjqpvDnNGE', 'JavaScript in 100 seconds', 'Fireship'],
  ['javascript|js', 'W6NZfCO5SIk', 'JavaScript for beginners', 'Programming with Mosh'],
  ['javascript|js', 'PkZNo7MFNFg', 'Learn JavaScript · Full course', 'freeCodeCamp.org'],
  ['photosynthesis|plant biology', 'sQK3Yr4Sc_k', 'Photosynthesis · Crash Course Biology', 'CrashCourse'],
  [
    'speaking|presentation|public speaking|spoken english',
    'eIho2S0ZahI',
    'How to speak so that people want to listen',
    'Julian Treasure · TED',
  ],
  ['speaking|public speaking|presentation', 'Unzc731iCUY', 'How to speak', 'MIT OpenCourseWare'],
  ['interview|interviews|career', 'qpkegRmPgis', 'How to prepare for an interview', 'Indeed'],
  ['web|html', 'HcOc7P5BMi4', 'HTML for beginners', 'Apna College', 'hi'],
  ['python', 'UrsmFxEIp5k', 'Python for beginners in Hindi', 'CodeWithHarry', 'hi'],
  ['python', 'vLqTf2b6GZw', 'Python for beginners · 90 minutes', 'Apna College', 'hi'],
  ['python', 'Y8Tko2YC5hA', 'What is Python?', 'Programming with Mosh'],
  ['html|css|web development', 'mU6anWqZJcc', 'Learn HTML5 and CSS3 from scratch', 'freeCodeCamp.org'],
  ['sql|mysql|database|databases', '7S_tz1z_5bA', 'SQL for beginners', 'Programming with Mosh'],
  ['sql|mysql|database|databases', 'HXV3zeQKqGY', 'SQL · Full database course', 'freeCodeCamp.org'],
  ['java', 'UmnCZ7-9yDY', 'Java for beginners', 'Apna College', 'hi'],
  ['java', 'xk4_1vDrzzo', 'Java full course', 'Bro Code'],
  ['java', 'A74TOX803D0', 'Java programming for beginners', 'freeCodeCamp.org'],
  ['c++|cpp', 'vLnPwxZdW4Y', 'C++ for beginners', 'freeCodeCamp.org'],
  ['c++|cpp', 'z9bZufPHFLU', 'An introduction to C++', 'Apna College', 'hi'],
  ['c programming|c language', 'KJgsSFOSQv0', 'C programming for beginners', 'freeCodeCamp.org'],
  ['c programming|c language', 'irqbmMNs2Bo', 'C programming with examples', 'Apna College', 'hi'],
  [
    'data science|statistics|probability',
    'xxpc-HPKN28',
    'Statistics and data science basics',
    'freeCodeCamp.org',
  ],
  ['mindfulness|stress|meditation', 'inpok4MKVLM', 'Five-minute meditation', 'Goodful'],
  ['revision|study skills|study techniques|exams', 'ukLnPbIffxE', 'How to study for exams', 'Ali Abdaal'],

  ['python', 'Z1Yd7upQsXY', 'Python for beginners · Variables', 'CS Dojo'],
  ['python', 'kqtD5dpn9C8', 'Python for beginners in one hour', 'Programming with Mosh'],
  ['python', 'rfscVS0vtbw', 'Learn Python · Full course', 'freeCodeCamp.org'],
  [
    'artificial intelligence|ai|machine learning|neural network|deep learning|chatgpt',
    '2ePf9rue1Ao',
    'What is artificial intelligence?',
    'Dr. Raj Ramesh',
  ],
  [
    'artificial intelligence|ai|machine learning|neural network|deep learning',
    'Gv9_4yMHFhI',
    'A gentle introduction to machine learning',
    'StatQuest',
  ],
  [
    'ai|artificial intelligence|machine learning|neural network|deep learning',
    'aircAruvnKk',
    'What is a neural network?',
    '3Blue1Brown',
  ],
  ['economics|economy|inflation', '3ez10ADR_gM', 'Intro to economics', 'CrashCourse'],
  ['economics|economy|inflation', 'PHe0bXAIuk0', 'How the economic machine works', 'Ray Dalio'],
  ['evolution', 'GhHOjC4oxh8', 'What is evolution?', 'Stated Clearly'],
  ['calculus|derivative|differentiation', 'WUvTyaaNkzM', 'The essence of calculus', '3Blue1Brown'],
  ['calculus|derivative|differentiation', 'rAof9Ld5sOg', 'Taking derivatives', 'Khan Academy'],
  [
    'programming|computer science|coding',
    'zOjov-2OZ0E',
    'Introduction to programming and computer science',
    'freeCodeCamp.org',
  ],
  ['git|github', '8JJ101D3knE', 'Git tutorial for beginners', 'Programming with Mosh'],
  ['node.js|nodejs', 'TlB_eWDSMt4', 'Node.js tutorial for beginners', 'Programming with Mosh'],
  ['investing|stocks|stock market', 'p7HKvqRI_Bo', 'How does the stock market work?', 'TED-Ed'],
  [
    'budget|budgeting|investing|payments|discount|financial literacy|personal finance|mutual fund|mutual funds|compound interest|compounding',
    '4j2emMn7UaI',
    'Financial literacy',
    'izzitEDU',
  ],
  ['mindfulness|stress', '8jPQjjsBbIc', 'How to stay calm when you know you’ll be stressed', 'TED'],
  ['habit|habits|journal', 'o7w5r5PfBKo', 'How to enjoy doing hard things', 'FightMediocrity'],
  ['web|html', 'UB1O30fR-EE', 'HTML crash course for beginners', 'Traversy Media'],
  ['web|css', 'yfoY53QXEnI', 'CSS crash course for beginners', 'Traversy Media'],
  [
    'excel|sheets|spreadsheets',
    'rwbho0CgEAE',
    'The beginner’s guide to Excel',
    'Technology for Teachers and Students',
  ],
  ['happiness|wellbeing', '8KkKuTCFvzI', 'What makes a good life?', 'TED'],
  ['study skills|learning techniques', '5MgBikgcWnY', 'The first 20 hours', 'TEDx Talks'],
]

// Direct links are reviewed catalogue entries. External providers set fees,
// enrolment requirements and the languages of their own material.
const courses = [
  [
    'phone|smartphone|smart phone|phone basics|mobile basics|smartphone basics',
    'https://beconnected.esafety.gov.au/topic-library/computer-basics-for-beginners/what-is-a-smartphone',
    'What is a smartphone?',
    'Be Connected',
  ],
  [
    'phone|android|smartphone|mobile phone|swipe|tap|navigation buttons',
    'https://support.google.com/android/answer/9079644?hl=en',
    'Move around your Android phone',
    'Google Help',
  ],
  [
    'phone|पीडीएफ|फ़ाइल|डाउनलोड|pdf|pdfs|download|downloads|file|files|documents|downloaded pdf|find a pdf|email a pdf|send a pdf|attach a pdf',
    'https://support.google.com/files/answer/15949407?hl=en',
    'Find, open and share a downloaded PDF',
    'Files by Google',
  ],
  [
    'phone|ईमेल|अटैच|email|e mail|gmail|email attachments|attach a pdf|email a pdf|send a pdf|attach|attachment|attachments',
    'https://support.google.com/mail/answer/6584?hl=en&co=GENIE.Platform%3DAndroid',
    'Attach a file in Gmail on Android',
    'Gmail Help',
  ],
  [
    'chores|clean|cleaning|housework|cleaning routine|cleaning supplies|house cleaning|cleaning surfaces|household cleaning',
    'https://www.cdc.gov/hygiene/about/when-and-how-to-clean-and-disinfect-your-home.html',
    'When and how to clean your home',
    'CDC',
  ],
  [
    'chores|laundry|wash clothes|washing clothes|sort laundry|washing machine|washing tips|clothes washing',
    'https://clevercare.info/eco-washing-tips/',
    'Sort and wash clothes',
    'Clevercare',
  ],
  [
    'care label|care labels|laundry symbols|washing symbols|laundry|washing clothes|garment care|fabric care',
    'https://clevercare.info/care-symbols-index/',
    'Read the symbols on a clothing label',
    'Clevercare',
  ],
  [
    'chores|housework|shared tasks|share chores|split chores|divide chores|household chores|share the load',
    'https://fairplaypolicy.org/the-cards/',
    'Divide household tasks with Fair Play cards',
    'Fair Play Policy Institute',
  ],
  [
    'vehicle|vehicle care|vehicle safety|car checks|car care|pre drive|pre trip|tyres|tyre|mirrors|car maintenance',
    'https://www.gov.uk/check-vehicle-safe#checks-you-should-carry-out',
    'Checks before driving a car',
    'GOV.UK · UK guidance',
  ],
  [
    'car service|service schedule|service reminder|servicing|vehicle service|सर्विस',
    'https://www.marutisuzuki.com/arena/service#how-do-i-know-my-car-needs-servicing',
    'When is my next service due?',
    'Maruti Suzuki · India',
  ],
  [
    'vehicle|vehicle care|car care|car maintenance|car service|service estimate|vehicle service|vehicle maintenance|mechanic|garage',
    'https://consumer.ftc.gov/articles/0211-auto-repair-basics#repair',
    'Choose a garage and ask for a written estimate',
    'FTC · US guidance',
  ],
  [
    'commute|commuting|fuel|fuel cost|fuel costs|petrol|diesel|mileage|travel budget|fuel budget|cost per km|transport cost',
    'https://www.v3cars.com/fuel-cost-calculator',
    'Calculate daily and monthly fuel costs in ₹',
    'V3Cars · India',
  ],
  [
    'commute|commuting|vehicle budget|car budget|car costs|ownership cost|ownership costs|cost of ownership|compare cars|running costs|transport budget',
    'https://www.v3cars.com/cost-of-ownership',
    'Compare car ownership costs in India',
    'V3Cars · India',
  ],
  [
    'python',
    'https://cs50.harvard.edu/python/',
    'Introduction to Programming with Python',
    'Harvard · CS50P',
  ],
  ['python', 'https://www.py4e.com/lessons', 'Python for Everybody', 'PY4E'],
  ['python', 'https://www.kaggle.com/learn/python', 'Python', 'Kaggle Learn'],
  [
    'sql|database|databases|mysql',
    'https://cs50.harvard.edu/sql/',
    'Introduction to Databases with SQL',
    'Harvard · CS50 SQL',
  ],
  ['sql|mysql', 'https://sqlbolt.com/', 'Interactive SQL lessons', 'SQLBolt'],
  ['java', 'https://java-programming.mooc.fi/', 'Java Programming', 'University of Helsinki'],
  ['rust|rustlang', 'https://doc.rust-lang.org/book/', 'The Rust Programming Language', 'Rust Project'],
  ['c++|cpp', 'https://www.learncpp.com/', 'Learn C++', 'LearnCpp'],
  ['react|reactjs|react.js', 'https://react.dev/learn', 'Learn React', 'React'],
  [
    'javascript|js|web|web development',
    'https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Scripting',
    'Dynamic scripting with JavaScript',
    'MDN',
  ],
  [
    'javascript|html|css|web|web development',
    'https://www.theodinproject.com/paths/foundations/courses/foundations',
    'Foundations',
    'The Odin Project',
  ],
  [
    'web development|django|web programming',
    'https://cs50.harvard.edu/web/',
    'Web Programming with Python and JavaScript',
    'Harvard · CS50W',
  ],
  [
    'computer science|c programming|c language|programming|coding|algorithms',
    'https://cs50.harvard.edu/x/',
    'Introduction to Computer Science',
    'Harvard · CS50x',
  ],
  ['git|github', 'https://skills.github.com/', 'GitHub Skills', 'GitHub'],
  [
    'ai|artificial intelligence|chatgpt|generative ai',
    'https://www.elementsofai.com/',
    'Elements of AI',
    'University of Helsinki',
  ],
  [
    'ai|artificial intelligence|chatgpt|generative ai',
    'https://www.deeplearning.ai/courses/ai-for-everyone/',
    'AI for Everyone',
    'DeepLearning.AI',
  ],
  [
    'machine learning|ml|deep learning|neural network|neural networks',
    'https://developers.google.com/machine-learning/crash-course',
    'Machine Learning Crash Course',
    'Google',
  ],
  [
    'machine learning|ml|data science',
    'https://www.kaggle.com/learn/intro-to-machine-learning',
    'Intro to Machine Learning',
    'Kaggle Learn',
  ],
  [
    'artificial intelligence|ai|machine learning',
    'https://cs50.harvard.edu/ai/',
    'Introduction to AI with Python',
    'Harvard · CS50 AI',
  ],
  [
    'data science|pandas|data analysis|data analytics',
    'https://www.kaggle.com/learn/pandas',
    'Pandas',
    'Kaggle Learn',
  ],
  [
    'data visualization|data science|data analysis|data analytics|charts',
    'https://www.kaggle.com/learn/data-visualization',
    'Data Visualization',
    'Kaggle Learn',
  ],
  ['sheets|excel|spreadsheets', 'https://edu.gcfglobal.org/en/excel/', 'Excel Foundations', 'LearnFree'],
  [
    'sheets|google sheets|spreadsheets',
    'https://edu.gcfglobal.org/en/googlespreadsheets/',
    'Google Sheets',
    'LearnFree',
  ],
  [
    'excel',
    'https://www.coursera.org/learn/excel-essentials',
    'Excel Skills for Business',
    'Coursera · Macquarie University',
  ],
  [
    'investing|stocks|shares|stock market|stock markets|nifty|sensex',
    'https://zerodha.com/varsity/module/introduction-to-stock-markets/',
    'Introduction to Stock Markets',
    'Zerodha Varsity',
  ],
  [
    'mutual funds|mutual fund|investing|personal finance|budget|compound interest|sip|compounding|financial literacy',
    'https://zerodha.com/varsity/module/personalfinance/',
    'Personal Finance and Mutual Funds',
    'Zerodha Varsity',
  ],
  [
    'budget|budgeting|saving|savings|personal finance|financial literacy|debt',
    'https://www.coursera.org/learn/financial-planning',
    'Financial Planning for Young Adults',
    'Coursera · University of Illinois',
  ],
  [
    'payments|upi|online safety|internet safety|scam|fraud',
    'https://edu.gcfglobal.org/en/internetsafety/',
    'Internet Safety',
    'LearnFree',
  ],
  [
    'discount|percent|percentages|percentage|interest',
    'https://edu.gcfglobal.org/en/percents/',
    'Percents',
    'LearnFree',
  ],
  ['discount|decimals', 'https://edu.gcfglobal.org/en/decimals/', 'Decimals', 'LearnFree'],
  [
    'shop|accounting|cash flow|bookkeeping',
    'https://www.coursera.org/learn/wharton-accounting',
    'Financial Accounting',
    'Coursera · Wharton',
  ],
  [
    'shop|business|startup|entrepreneurship',
    'https://www.coursera.org/learn/entrepreneurship-1',
    'Entrepreneurship I',
    'Coursera · Wharton',
  ],
  [
    'marketing|digital marketing',
    'https://www.coursera.org/learn/marketing-digital',
    'Marketing in a Digital World',
    'Coursera · University of Illinois',
  ],
  [
    'economy|economics|inflation|banking',
    'https://www.coursera.org/learn/money-banking',
    'Economics of Money and Banking',
    'Coursera · Columbia University',
  ],
  [
    'economics|microeconomics|economy|supply and demand',
    'https://ocw.mit.edu/courses/14-01sc-principles-of-microeconomics-fall-2011/',
    'Principles of Microeconomics',
    'MIT OpenCourseWare',
  ],
  [
    'interview|interviews|career',
    'https://edu.gcfglobal.org/en/interviewingskills/',
    'Interviewing Skills',
    'LearnFree',
  ],
  [
    'speaking|presentation|public speaking',
    'https://www.coursera.org/learn/public-speaking',
    'Introduction to Public Speaking',
    'Coursera · University of Washington',
  ],
  [
    'english|spoken english|english speaking|speaking',
    'https://learnenglish.britishcouncil.org/skills/speaking',
    'Practise English speaking',
    'British Council',
  ],
  [
    'sewing|stitching|sew',
    'https://www.instructables.com/Hand-Sewing-Class/',
    'Hand Sewing Class',
    'Instructables',
  ],
  [
    'poster|graphic design|typography|design',
    'https://edu.gcfglobal.org/en/beginning-graphic-design/',
    'Beginning Graphic Design',
    'LearnFree',
  ],
  [
    'plants|gardening|garden',
    'https://www.rhs.org.uk/beginners-guide',
    'Beginner’s guide to gardening',
    'Royal Horticultural Society',
  ],
  [
    'plants|photosynthesis|plant biology',
    'https://www.coursera.org/learn/plantknows',
    'What a Plant Knows',
    'Coursera · Tel Aviv University',
  ],
  [
    'cooking|nutrition|food',
    'https://www.coursera.org/learn/food-and-health',
    'Introduction to Food and Health',
    'Coursera · Stanford',
  ],
  [
    'mindfulness|stress|meditation|journal|journaling',
    'https://www.coursera.org/learn/mindfulness',
    'De-Mystifying Mindfulness',
    'Coursera · Leiden University',
  ],
  [
    'wellbeing|happiness|habits|journal|journaling',
    'https://www.coursera.org/learn/the-science-of-well-being',
    'The Science of Well-Being',
    'Coursera · Yale',
  ],
  [
    'study skills|how to learn|revision|exams',
    'https://www.coursera.org/learn/learning-how-to-learn',
    'Learning How to Learn',
    'Coursera',
  ],
  [
    'biology|photosynthesis|evolution|genetics',
    'https://ocw.mit.edu/courses/7-01sc-fundamentals-of-biology-fall-2011/',
    'Fundamentals of Biology',
    'MIT OpenCourseWare',
  ],
  [
    'physics|gravity|mechanics',
    'https://ocw.mit.edu/courses/8-01sc-classical-mechanics-fall-2016/',
    'Classical Mechanics',
    'MIT OpenCourseWare',
  ],
  [
    'earth|sustainability|climate|environment',
    'https://www.coursera.org/learn/sustainability',
    'Introduction to Sustainability',
    'Coursera · University of Illinois',
  ],
  [
    'calculus|differentiation|derivative|integration',
    'https://ocw.mit.edu/courses/18-01sc-single-variable-calculus-fall-2010/',
    'Single Variable Calculus',
    'MIT OpenCourseWare',
  ],
  [
    'linear algebra|matrix|matrices|vectors',
    'https://ocw.mit.edu/courses/18-06sc-linear-algebra-fall-2011/',
    'Linear Algebra',
    'MIT OpenCourseWare',
  ],
  [
    'astronomy|space|astrobiology|planets',
    'https://www.coursera.org/learn/astrobio',
    'Astrobiology · Exploring Other Worlds',
    'Coursera · University of Arizona',
  ],
  [
    'psychology',
    'https://www.coursera.org/learn/social-psychology',
    'Social Psychology',
    'Coursera · Wesleyan University',
  ],
  [
    'music|classical music',
    'https://www.coursera.org/learn/introclassicalmusic',
    'Introduction to Classical Music',
    'Coursera · Yale',
  ],
]
const hindiCourses = {
  'https://support.google.com/android/answer/9079644?hl=en': [
    'https://support.google.com/android/answer/9079644?hl=hi',
    'Android फ़ोन पर ऐप्लिकेशन के बीच कैसे जाएं',
  ],
  'https://support.google.com/files/answer/15949407?hl=en': [
    'https://support.google.com/files/answer/15949407?hl=hi',
    'डाउनलोड की गई PDF ढूंढें, खोलें और शेयर करें',
  ],
  'https://support.google.com/mail/answer/6584?hl=en&co=GENIE.Platform%3DAndroid': [
    'https://support.google.com/mail/answer/6584?hl=hi&co=GENIE.Platform%3DAndroid',
    'Android पर Gmail में फ़ाइल अटैच करें',
  ],
  'https://clevercare.info/eco-washing-tips/': [
    'https://clevercare.info/hi/eco-washing-tips/',
    'कपड़ों को छांटें और धोएं',
  ],
  'https://clevercare.info/care-symbols-index/': [
    'https://clevercare.info/hi/care-symbols-index/',
    'कपड़ों के लेबल पर दिए चिह्न समझें',
  ],
}

// Match complete phrases so "Java" never scores for "JavaScript". A direct
// learner match outranks a broader term suggested by the model.
function words(text) {
  return (
    ' ' +
    text
      .toLowerCase()
      .replace(/[^\p{L}\p{N}\p{M}+]+/gu, ' ')
      .trim() +
    ' '
  )
}
export function rank(request, term, title, lang) {
  const fields = [words(term), words(title || ''), words(request.course || ''), words(request.path || '')]
  const choose = (rows, video) => {
    const scored = []
    for (const [tags, id, name, source, language = 'en'] of rows) {
      let match = 0
      for (const tag of tags.split('|')) {
        const keyword = words(tag)
        const index = fields.findIndex((text) => text.includes(keyword))
        if (index < 0) continue
        const weight = [45, 44, 30, 28][index]
        match = Math.max(match, weight + (fields[index] === keyword ? 15 : 0) + Math.min(tag.length, 13))
      }
      if (!match) continue
      if (video && language !== 'en' && language !== lang) continue
      if (video && language === lang && language !== 'en') match += 20
      if (video && request.minutes <= 5 && /full course|hour|90 minutes/i.test(name)) match -= 5
      if (!video && request.minutes <= 5 && /LearnFree|Kaggle|PY4E|Varsity/.test(source)) match += 4
      if (!video && request.level === 1 && /Harvard|MIT/.test(source)) match += 4
      if (lang === 'hi') {
        if (video && id === '98X7Rw2_cCo') continue
        if (!video && hindiCourses[id]) {
          const [url, name] = hindiCourses[id]
          scored.push({ match, url, name, source, language: 'hi' })
          continue
        }
      }
      scored.push({
        match,
        url: video ? 'https://www.youtube.com/watch?v=' + id : id,
        name,
        source,
        language,
      })
    }
    return scored.sort((a, b) => b.match - a.match).slice(0, video ? 3 : 2)
  }
  return { videos: choose(curated, true), courses: choose(courses, false), term: title || term }
}
